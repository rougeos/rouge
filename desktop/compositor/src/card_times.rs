//! What a frame costs the card, step by step (T1563): timer queries
//! (`GL_EXT_disjoint_timer_query`) round each step's own render target, and
//! beside them the drawing thread's own CPU time and the time to the card's
//! fence. Off until the control command `card_times` asks, and then nothing
//! here waits for the card: a frame's queries are read at a later frame, or
//! when the readings are asked for.
//!
//! - **One query at a time** (the extension allows no more): `steps` times each
//!   step on its own, `one` times the whole pass with a single query, to hold
//!   against the sum of the steps. A card that draws in tiles does its work a
//!   render target at a time, and may move it past a query's end: where the two
//!   disagree, the split between the steps is not to be trusted.
//! - **Where a query ends**: one round a frame of the library's ends after that frame was flushed.
//!   A driver is to count it all the same; the trial holds the steps' sum against `one` and
//!   against the whole pass, to catch a driver that does not.
//! - **A query never splits a render target**: it begins and ends between them.
//!   Those round a frame of the library's are begun through `with_context`, which
//!   flushes: what was drawn into other targets is handed over a little sooner.
//! - **Disjoint**: when the driver says that its clock jumped, what was read and
//!   what is still to be read is thrown away, and counted.
//!
//! - **Slow passes** (`slow`, off by itself): where a pass's time went by its parts, on the
//!   wall and on the processor, with what happened to the thread meanwhile. A pass of
//!   `SLOW_MS` or more is kept whole. It needs no query, so it runs in any mode.
//! - **Calls without pixels** (`calls`): each pass makes what one blur asks of the driver, on
//!   a picture of next to nothing (blur.rs, `calls_only`), to tell many calls from a blur.
//!
//! The state lives with the renderer, in its context's user data, so that the
//! steps find it where they draw.

use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    rc::Rc,
    time::Instant,
};

use smithay::backend::renderer::gles::{GlesRenderer, ffi};

/// Frames whose queries may be waiting to be read; one past them is not measured.
const RING: usize = 8;
/// The most readings kept of one step, the newest.
const KEPT: usize = 4096;
/// A pass is slow from this much on the wall or on the processor, or `SLOW_WHOLE_MS` to the fence.
const SLOW_MS: f64 = 2.0;
const SLOW_WHOLE_MS: f64 = 4.0;
/// The most slow passes kept, the newest.
const SLOW_KEPT: usize = 500;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Off,
    Steps,
    One,
}

/// A step of a pass, each drawn into a render target of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// What is behind a material, drawn for its blur to read.
    Behind,
    /// The blur's halvings, and its doublings but the last.
    Halve,
    Double,
    /// The last doubling, into the material's picture.
    Last,
    /// A window on its way in, drawn into a picture of its own (entering.rs).
    Window,
    /// The shrink way's picture.
    Picture,
    /// A desktop's, while the row moves (row.rs).
    Card,
    /// The blur of the whole desktop, on the lock's move (lock_move.rs).
    Soften,
    /// The output's own pass.
    Frame,
    /// The whole pass in one query (`Mode::One`).
    One,
}

const STEPS: [(Step, &str); 10] = [
    (Step::Behind, "behind"),
    (Step::Halve, "halve"),
    (Step::Double, "double"),
    (Step::Last, "last"),
    (Step::Window, "window"),
    (Step::Picture, "picture"),
    (Step::Card, "card"),
    (Step::Soften, "soften"),
    (Step::Frame, "frame"),
    (Step::One, "one"),
];

/// A part of a pass, for where its time went.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    /// All that is none of the others.
    Other,
    /// A blur's textures.
    Pictures,
    Behind,
    Filter,
    /// The output's own pass, and what of the prepass comes after the last blur.
    Output,
    Flush,
}

const PARTS: [&str; 6] = ["other", "pictures", "behind", "filter", "output", "flush"];

/// What the kernel counted of this thread: page faults (served from memory, read from disk),
/// and switches away from it (it gave way, it was made to).
fn usage() -> [i64; 4] {
    // SAFETY: writes one rusage of ours, zeros being a valid one.
    unsafe {
        let mut u: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_THREAD, &mut u);
        [u.ru_minflt as i64, u.ru_majflt as i64, u.ru_nvcsw as i64, u.ru_nivcsw as i64]
    }
}

/// The core the thread is on.
fn core() -> i32 {
    // SAFETY: no argument.
    unsafe { libc::sched_getcpu() }
}

/// One pass as it is traced.
struct Trace {
    n: u64,
    /// Since the last slow one (0: there was none).
    gap: u64,
    at: (Instant, f64),
    wall: [f64; PARTS.len()],
    cpu: [f64; PARTS.len()],
    began: [i64; 4],
    usage: [i64; 4],
    cores: (i32, i32),
    textures: u32,
    whole: Option<f64>,
}

impl Trace {
    fn mark(&mut self, part: Part) {
        let now = (Instant::now(), thread_cpu_ms());
        self.wall[part as usize] += now.0.duration_since(self.at.0).as_secs_f64() * 1000.0;
        self.cpu[part as usize] += now.1 - self.at.1;
        self.at = now;
    }

    fn json(&self) -> serde_json::Value {
        let round = |v: f64| (v * 100.0).round() / 100.0;
        serde_json::json!({
            "n": self.n, "gap": self.gap, "whole": self.whole.map(round),
            "wall": self.wall.map(round), "cpu": self.cpu.map(round),
            "faults": [self.usage[0], self.usage[1]], "switches": [self.usage[2], self.usage[3]],
            "cores": [self.cores.0, self.cores.1], "textures": self.textures,
        })
    }
}

/// The passes traced: all of them in sum, the slow ones one by one.
#[derive(Default)]
struct Traces {
    now: Option<Trace>,
    /// Ended, its time to the fence not known yet.
    ended: Option<Trace>,
    passes: u64,
    over: u64,
    last_slow: u64,
    wall: Series,
    cpu: Series,
    part_wall: [Series; PARTS.len()],
    part_cpu: [Series; PARTS.len()],
    /// How many passes ended on each core.
    cores: BTreeMap<i32, u64>,
    slow: VecDeque<Trace>,
}

impl Traces {
    /// The ended pass is kept, whether its time to the fence came or not.
    fn settle(&mut self) {
        let Some(mut t) = self.ended.take() else { return };
        let (wall, cpu): (f64, f64) = (t.wall.iter().sum(), t.cpu.iter().sum());
        self.wall.push(wall);
        self.cpu.push(cpu);
        for k in 0..PARTS.len() {
            self.part_wall[k].push(t.wall[k]);
            self.part_cpu[k].push(t.cpu[k]);
        }
        *self.cores.entry(t.cores.1).or_default() += 1;
        if wall < SLOW_MS && cpu < SLOW_MS && t.whole.is_none_or(|w| w < SLOW_WHOLE_MS) {
            return;
        }
        t.gap = if self.last_slow == 0 { 0 } else { t.n - self.last_slow };
        self.last_slow = t.n;
        self.over += 1;
        if self.slow.len() == SLOW_KEPT {
            self.slow.pop_front();
        }
        self.slow.push_back(t);
    }

    fn json(&mut self) -> serde_json::Value {
        self.settle();
        let by_part = |v: &[Series; PARTS.len()]| v.iter().map(Series::report).collect::<Vec<_>>();
        serde_json::json!({
            "parts": PARTS, "passes": self.passes, "over": self.over,
            "wall": self.wall.report(), "cpu": self.cpu.report(),
            "part_wall": by_part(&self.part_wall), "part_cpu": by_part(&self.part_cpu),
            "cores": self.cores, "slow": self.slow.iter().map(Trace::json).collect::<Vec<_>>(),
        })
    }
}

/// What `calls` keeps from one pass to the next, as a material's blur does.
#[derive(Default)]
pub struct Load {
    pub chain: crate::blur::Sets<Vec<smithay::backend::renderer::gles::GlesTexture>>,
    pub picture: Option<smithay::backend::renderer::gles::GlesTexture>,
}

/// A frame's queries, and the pixels its steps wrote and read.
#[derive(Default)]
struct Frame {
    queries: Vec<(Step, ffi::types::GLuint)>,
    px: [(u64, u64); STEPS.len()],
}

/// The newest readings of one quantity.
#[derive(Default)]
struct Series(VecDeque<f64>);

impl Series {
    fn push(&mut self, v: f64) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back(v);
    }

    /// null with no reading: the median, the 90th, 95th and 99th of a hundred, the largest, and how many.
    fn report(&self) -> serde_json::Value {
        let mut v: Vec<f64> = self.0.iter().copied().collect();
        v.sort_by(f64::total_cmp);
        let Some(&max) = v.last() else { return serde_json::Value::Null };
        let at = |p: usize| v[(v.len() * p).div_ceil(100).max(1) - 1];
        serde_json::json!({"median": at(50), "p90": at(90), "p95": at(95), "p99": at(99), "max": max, "n": v.len()})
    }
}

#[derive(Default)]
struct Inner {
    mode: Mode,
    /// Why the card's steps cannot be read, when they cannot.
    why: Option<&'static str>,
    software: bool,
    free: Vec<ffi::types::GLuint>,
    /// The frame being drawn, and those drawn whose queries are not read yet.
    now: Option<Frame>,
    waiting: VecDeque<Frame>,
    /// The step whose query is open. Only that step ends it: with one query round the whole
    /// pass (`Mode::One`), the steps within it end nothing.
    open: Option<Step>,
    /// Slow passes traced, when asked.
    traces: Option<Traces>,
    /// The output's scale, when each pass makes a blur's calls; and what that keeps.
    calls: Option<f64>,
    load: Load,
    /// The drawing thread's CPU time as the frame began.
    cpu_began: f64,
    /// Frames drawn while on, those of them not measured (the ring full), and those
    /// thrown away for a disjoint clock.
    frames: u64,
    skipped: u64,
    disjoint: u64,
    /// ms: each step's card time a frame, the CPU's, and the start of a pass to its fence.
    card: [Series; STEPS.len()],
    cpu: Series,
    whole: Series,
    /// Pixels written and read by each step, over the frames that were read.
    px: [(u64, u64, u64); STEPS.len()],
}

/// The handle: one for a renderer.
#[derive(Clone, Default)]
pub struct CardTimes(Rc<RefCell<Inner>>);

/// The renderer's own, when it was ever asked for.
pub fn of(r: &GlesRenderer) -> Option<CardTimes> {
    r.egl_context().user_data().get::<CardTimes>().cloned()
}

fn thread_cpu_ms() -> f64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec of ours.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    t.tv_sec as f64 * 1000.0 + t.tv_nsec as f64 / 1e6
}

/// Why the driver's timers cannot be used, or none; and whether it draws in software.
fn probe(r: &mut GlesRenderer) -> (Option<&'static str>, bool) {
    r.with_context(|gl| {
        // SAFETY: the context is current; the strings are the driver's, read at once.
        unsafe {
            let text = |name| {
                let p = gl.GetString(name);
                if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr(p.cast()).to_string_lossy().into_owned() }
            };
            let renderer = text(ffi::RENDERER).to_ascii_lowercase();
            let software = ["llvmpipe", "softpipe", "swrast"].iter().any(|s| renderer.contains(s));
            if !text(ffi::EXTENSIONS).split(' ').any(|e| e == "GL_EXT_disjoint_timer_query") {
                return (Some("the driver has no GL_EXT_disjoint_timer_query"), software);
            }
            let mut bits = 0;
            gl.GetQueryivEXT(ffi::TIME_ELAPSED_EXT, ffi::QUERY_COUNTER_BITS_EXT, &mut bits);
            ((bits == 0).then_some("the driver's timer has no bits"), software)
        }
    })
    .unwrap_or((Some("the context could not be made current"), false))
}

/// Sets what is measured, and forgets every reading. `slow`: passes are traced. `calls`: each
/// pass makes a blur's calls, at this scale.
pub fn set(r: &mut GlesRenderer, mode: Mode, slow: bool, calls: Option<f64>) {
    if of(r).is_none() {
        let t = CardTimes::default();
        r.egl_context().user_data().insert_if_missing(|| t);
    }
    let Some(t) = of(r) else { return };
    let (why, software) = probe(r);
    let s: &mut Inner = &mut t.0.borrow_mut();
    let mut ids = std::mem::take(&mut s.free);
    ids.extend(s.waiting.drain(..).chain(s.now.take()).flat_map(|f| f.queries).map(|(_, id)| id));
    if !ids.is_empty() {
        // SAFETY: queries of ours, none open between frames.
        let _ = r.with_context(|gl| unsafe { gl.DeleteQueriesEXT(ids.len() as i32, ids.as_ptr()) });
    }
    *s = Inner { mode, why, software, traces: slow.then(Traces::default), calls, ..Inner::default() };
}

/// A pass begins: what was measured before is read if the card has it, and this one is measured
/// if there is room. None: not measuring.
pub fn frame_begin(r: &mut GlesRenderer) -> Option<CardTimes> {
    let t = of(r).filter(|t| {
        let s = t.0.borrow();
        s.mode != Mode::Off || s.traces.is_some() || s.calls.is_some()
    })?;
    t.collect(r);
    let calls = {
        let mut s = t.0.borrow_mut();
        s.cpu_began = thread_cpu_ms();
        let has_room = s.mode != Mode::Off && s.why.is_none() && s.waiting.len() < RING;
        s.now = has_room.then(Frame::default);
        if let Some(traces) = &mut s.traces {
            traces.settle();
            traces.passes += 1;
            let zeros = [0.0; PARTS.len()];
            traces.now = Some(Trace { n: traces.passes, gap: 0, at: (Instant::now(), thread_cpu_ms()), wall: zeros, cpu: zeros, began: usage(), usage: [0; 4], cores: (core(), 0), textures: 0, whole: None });
        }
        s.calls.map(|scale| (scale, std::mem::take(&mut s.load)))
    };
    t.begin_on(r, Step::One);
    if let Some((scale, mut load)) = calls {
        if let Err(e) = crate::blur::calls_only(r, scale, &mut load) {
            tracing::warn!("card_times: a blur's calls could not be made ({e})");
        }
        t.0.borrow_mut().load = load;
    }
    Some(t)
}

/// The pass ends. `drawn`: it drew a frame; else its readings are not wanted.
pub fn frame_end(r: &mut GlesRenderer, t: &CardTimes, drawn: bool) {
    t.mark(Part::Output);
    t.end_on(r, Step::Frame);
    t.end_on(r, Step::One);
    // The queries' ends come after the pass's own flush: left there, they reach the card with
    // the next frame, and the wait between two frames is counted as this one's work.
    // SAFETY: the renderer's own context, current; no argument.
    let _ = r.with_context(|gl| unsafe { gl.Flush() });
    t.mark(Part::Flush);
    let mut s = t.0.borrow_mut();
    let cpu = thread_cpu_ms() - s.cpu_began;
    let now = s.now.take();
    if let Some(traces) = &mut s.traces
        && let Some(mut pass) = traces.now.take().filter(|_| drawn)
    {
        let after = usage();
        pass.usage = std::array::from_fn(|k| after[k] - pass.began[k]);
        pass.cores.1 = core();
        traces.ended = Some(pass);
    }
    if !drawn {
        s.free.extend(now.into_iter().flat_map(|f| f.queries).map(|(_, id)| id));
        return;
    }
    s.frames += 1;
    s.cpu.push(cpu);
    match now {
        Some(f) => s.waiting.push_back(f),
        None if s.why.is_none() && s.mode != Mode::Off => s.skipped += 1,
        None => {}
    }
}

impl CardTimes {
    fn wants(&self, step: Step) -> bool {
        let s = self.0.borrow();
        s.now.is_some() && (s.mode == Mode::One) == (step == Step::One)
    }

    /// A query opened round `step`, if it is measured. The context is current.
    pub fn begin(&self, gl: &ffi::Gles2, step: Step) {
        if !self.wants(step) {
            return;
        }
        let s: &mut Inner = &mut self.0.borrow_mut();
        let mut id = s.free.pop().unwrap_or(0);
        // SAFETY: the context is current; no query of this target is open.
        unsafe {
            if id == 0 {
                gl.GenQueriesEXT(1, &mut id);
            }
            gl.BeginQueryEXT(ffi::TIME_ELAPSED_EXT, id);
        }
        // TEMPORARY fault (T2795): this step is left out of the count.
        if std::env::var("MEASURE_DROP").is_ok_and(|d| d == format!("{step:?}").to_lowercase()) {
            // SAFETY: as above.
            unsafe { gl.EndQueryEXT(ffi::TIME_ELAPSED_EXT) };
            if let Some(f) = &mut s.now {
                f.queries.push((step, id));
            }
            return;
        }
        if let Some(f) = &mut s.now {
            f.queries.push((step, id));
            s.open = Some(step);
        }
    }

    /// The query `step` opened, closed; nothing when another's is open, or none.
    pub fn end(&self, gl: &ffi::Gles2, step: Step) {
        let mut s = self.0.borrow_mut();
        if s.open == Some(step) {
            s.open = None;
            // SAFETY: the context is current; `begin` opened it.
            unsafe { gl.EndQueryEXT(ffi::TIME_ELAPSED_EXT) };
        }
    }

    /// `begin` where no context is at hand: round a frame of the library's.
    pub fn begin_on(&self, r: &mut GlesRenderer, step: Step) {
        if self.wants(step) {
            let _ = r.with_context(|gl| self.begin(gl, step));
        }
    }

    pub fn end_on(&self, r: &mut GlesRenderer, step: Step) {
        if self.0.borrow().open == Some(step) {
            let _ = r.with_context(|gl| self.end(gl, step));
        }
    }

    /// Pixels `step` wrote and read in this frame (`read` 0: not known).
    pub fn pixels(&self, step: Step, written: u64, read: u64) {
        if let Some(f) = &mut self.0.borrow_mut().now {
            let p = &mut f.px[step as usize];
            *p = (p.0 + written, p.1 + read);
        }
    }

    /// The pass that drew took this long, to the card's fence (backend.rs, `pass_took`).
    pub fn whole(&self, ms: f64) {
        let mut s = self.0.borrow_mut();
        if s.mode != Mode::Off {
            s.whole.push(ms);
        }
        if let Some(traces) = &mut s.traces {
            if let Some(pass) = &mut traces.ended {
                pass.whole = Some(ms);
            }
            traces.settle();
        }
    }

    /// The time since the last mark was `part`'s.
    pub fn mark(&self, part: Part) {
        if let Some(pass) = self.0.borrow_mut().traces.as_mut().and_then(|t| t.now.as_mut()) {
            pass.mark(part);
        }
    }

    /// `n` textures were made in this pass.
    pub fn textures(&self, n: usize) {
        if let Some(pass) = self.0.borrow_mut().traces.as_mut().and_then(|t| t.now.as_mut()) {
            pass.textures += n as u32;
        }
    }

    /// The frames whose queries the card has answered, oldest first; never waited for.
    fn collect(&self, r: &mut GlesRenderer) {
        let s: &mut Inner = &mut self.0.borrow_mut();
        if s.waiting.is_empty() {
            return;
        }
        let _ = r.with_context(|gl| {
            let mut read: Vec<(Frame, [Option<f64>; STEPS.len()])> = Vec::new();
            // SAFETY: the context is current; the queries are ours and ended.
            unsafe {
                while let Some(f) = s.waiting.front() {
                    // Answered in the order they ended: the last one's answer means all.
                    let mut ready = 1;
                    if let Some(&(_, id)) = f.queries.last() {
                        gl.GetQueryObjectuivEXT(id, ffi::QUERY_RESULT_AVAILABLE_EXT, &mut ready);
                    }
                    if ready == 0 {
                        break;
                    }
                    let Some(f) = s.waiting.pop_front() else { break };
                    let mut ms = [None; STEPS.len()];
                    for &(step, id) in &f.queries {
                        let mut ns = 0;
                        gl.GetQueryObjectui64vEXT(id, ffi::QUERY_RESULT_EXT, &mut ns);
                        *ms[step as usize].get_or_insert(0.0) += ns as f64 / 1e6;
                    }
                    read.push((f, ms));
                }
                // Asked after the reading: it speaks of all that was read since it was last asked.
                let mut jumped = 0;
                gl.GetIntegerv(ffi::GPU_DISJOINT_EXT, &mut jumped);
                if jumped != 0 {
                    s.disjoint += (read.len() + s.waiting.len()) as u64;
                    let thrown: Vec<Frame> = read.drain(..).map(|(f, _)| f).chain(s.waiting.drain(..)).collect();
                    s.free.extend(thrown.into_iter().flat_map(|f| f.queries).map(|(_, id)| id));
                }
            }
            for (f, ms) in read {
                for (k, ms) in ms.into_iter().enumerate() {
                    if let Some(ms) = ms {
                        s.card[k].push(ms);
                    }
                    let (w, r) = f.px[k];
                    if w > 0 {
                        let p = &mut s.px[k];
                        *p = (p.0 + w, p.1 + r, p.2 + 1);
                    }
                }
                s.free.extend(f.queries.iter().map(|(_, id)| *id));
            }
        });
    }

    /// What was read so far, for the control command. `px`: written and read a frame, their mean
    /// over the frames that had the step.
    pub fn report(&self, r: &mut GlesRenderer) -> serde_json::Value {
        self.collect(r);
        let traces = self.0.borrow_mut().traces.as_mut().map(Traces::json);
        let s = self.0.borrow();
        let card: serde_json::Map<_, _> = STEPS.iter().map(|&(step, name)| (name.to_string(), s.card[step as usize].report())).collect();
        let px: serde_json::Map<_, _> = STEPS
            .iter()
            .filter_map(|&(step, name)| {
                let (w, r, n) = s.px[step as usize];
                (n > 0).then(|| (name.to_string(), serde_json::json!({"written": w / n, "read": r / n})))
            })
            .collect();
        serde_json::json!({
            "mode": s.mode, "why": s.why, "software": s.software, "frames": s.frames, "skipped": s.skipped,
            "disjoint": s.disjoint, "card": card, "px": px, "cpu": s.cpu.report(), "whole": s.whole.report(), "traces": traces,
        })
    }
}
