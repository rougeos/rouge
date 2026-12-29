//! What an app may have here at once (T109; README, "What an app may have").
//!
//! What an app makes is memory of ours, and what it shows is walked in every pass. Each kind has its
//! limit, and the limits are of the app: of all its connections, its processes and its sandboxes
//! together (`clients::Key`). They stand far above what real apps have (README, with what was
//! counted). An app that goes past one is ended with the protocol's error for it, and a line in the
//! log says which. The desktop's own pieces have no limit.
//!
//! - **Objects, surfaces, windows** are counted by looking, and not as they are made: what the
//!   library has of an app is the truth, whatever way an object came and went. An app is looked at
//!   after `LOOK` requests, or half as many as it had objects, so a look costs each request the
//!   same however many there are; and everyone is every `ALL`, for what comes by no request of ours.
//! - **Commits that wait** for a parent's, or behind one that is held, are each a copy of all that a
//!   surface has.
//! - **A region's rectangles** past a limit are not taken, and nobody is ended: a window of an odd
//!   shape, as an X11 program may have, has one for each of its rows.
//! - **Pictures** in shared memory are copied to the graphics card's memory, or to ours. Those of parts that
//!   follow their window's commits are taken in with the window's, and counted there.
//! - **All of them together** (`weigh`): where the desktop's own memory comes to more than half of the
//!   computer's, the app that made it grow is ended, and never one that has what it had before.

use std::{
    collections::HashMap,
    sync::{
        Arc, OnceLock, PoisonError,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::utils::RendererSurfaceStateUserData,
    reexports::wayland_server::{
        Client, DisplayHandle, Resource,
        backend::{ClientId, ObjectId},
        protocol::wl_surface::WlSurface,
    },
    wayland::{
        compositor::{Cacheable, SurfaceData, TraversalAction, is_sync_subsurface, with_states, with_surface_tree_upward},
        shm::with_buffer_contents,
    },
};

use crate::{
    clients::Peer,
    state::{ClientState, Comp},
    test_hooks::{self, Hook},
};

/// Everything an app has made and not destroyed, of every kind.
const OBJECTS: u32 = 16_384;
const SURFACES: u32 = 2_048;
/// Windows, and what opens from them.
const WINDOWS: u32 = 512;
/// Commits that are not taken in yet.
const WAITS: u32 = 4_096;
/// A region's rectangles, and those of all of an app's regions.
const RECTS: u32 = 4_096;
const RECTS_IN_ALL: u32 = 262_144;
/// The bytes of the pictures its surfaces show from shared memory: this, or a quarter of what the
/// computer has.
const PICTURES: u64 = 2 << 30;

const LOOK: u32 = 1_024;
const ALL: Duration = Duration::from_secs(10);

/// The desktop's own memory, past which the app that made it grow is ended: this, or half of what the
/// computer has. Far above what a day's work comes to.
const HEAVY: u64 = 8 << 30;
/// How often that is looked at, and how long what was ended has to go.
const WEIGH: Duration = Duration::from_secs(1);
const GOES: Duration = Duration::from_secs(2);
/// What an object comes to with us, and a region's rectangle.
const AN_OBJECT: u64 = 1_024;
const A_RECT: u64 = 16;

/// What one app has, as far as it is counted as it comes.
#[derive(Debug, Default)]
pub struct Share {
    /// Requests since it was last looked at, and after how many it is again.
    asked: AtomicU32,
    due: AtomicU32,
    waits: AtomicU32,
    rects: AtomicU32,
    pictures: AtomicU64,
    /// The objects it had when it was last looked at, and its weight when the desktop was last under half of `HEAVY`.
    objects: AtomicU32,
    before: AtomicU64,
    /// The most of each it was seen with.
    most: [AtomicU32; 3],
    most_waits: AtomicU32,
    most_pictures: AtomicU64,
    most_rects: AtomicU32,
    /// The log says that a region's rectangles were not all taken.
    told: AtomicBool,
}

/// A surface's part of it, with the surface.
#[derive(Debug)]
struct Part {
    share: Arc<Share>,
    waits: AtomicU32,
    pictures: AtomicU64,
}

/// How many commits a state of a surface is made of. The library keeps it with the state, and adds it up as it puts
/// states together: so what is taken in says how many it was, whichever commits still wait behind it.
#[derive(Default)]
struct Commits(u32);

impl Cacheable for Commits {
    fn commit(&mut self, _: &DisplayHandle) -> Self {
        std::mem::take(self)
    }

    fn merge_into(self, into: &mut Self, _: &DisplayHandle) {
        into.0 = into.0.saturating_add(self.0);
    }
}

impl Part {
    fn taken(&self, commits: u32) {
        self.waits.fetch_sub(commits, Relaxed);
        self.share.waits.fetch_sub(commits, Relaxed);
    }

    /// Its picture comes to so many bytes now. What all of the app's do then.
    fn shows(&self, bytes: u64) -> u64 {
        let more = bytes.wrapping_sub(self.pictures.swap(bytes, Relaxed));
        let all = self.share.pictures.fetch_add(more, Relaxed).wrapping_add(more);
        self.share.most_pictures.fetch_max(all, Relaxed);
        all
    }
}

/// What the library has of an app now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Has {
    objects: u32,
    surfaces: u32,
    windows: u32,
}

impl Has {
    fn add(&mut self, interface: &str) {
        self.objects += 1;
        match interface {
            "wl_surface" => self.surfaces += 1,
            "xdg_surface" | "zwlr_layer_surface_v1" => self.windows += 1,
            _ => {}
        }
    }

    /// Which limit it is past, as the log and the app are told.
    fn too_many(self) -> Option<String> {
        [(self.windows, WINDOWS, "windows"), (self.surfaces, SURFACES, "surfaces"), (self.objects, OBJECTS, "objects")]
            .into_iter()
            .find(|(n, most, _)| n > most)
            .map(|(_, most, what)| format!("it has more than {most} {what}"))
    }

    /// After how many requests it is looked at again.
    fn next(self) -> u32 {
        LOOK.max(self.objects / 2)
    }
}

impl Share {
    /// One more request; whether it is time to look.
    fn is_due(&self) -> bool {
        self.asked.fetch_add(1, Relaxed) + 1 >= self.due.load(Relaxed).max(LOOK)
    }

    fn seen(&self, has: Has) {
        self.asked.store(0, Relaxed);
        self.due.store(has.next(), Relaxed);
        self.objects.store(has.objects, Relaxed);
        for (most, n) in self.most.iter().zip([has.objects, has.surfaces, has.windows]) {
            most.fetch_max(n, Relaxed);
        }
    }

    /// About what it comes to in the desktop's own memory.
    fn weight(&self) -> u64 {
        let [objects, rects] = [&self.objects, &self.rects].map(|n| u64::from(n.load(Relaxed)));
        self.pictures.load(Relaxed) + objects * AN_OBJECT + rects * A_RECT
    }

    /// Whether one more rectangle is taken, for a region that has `of_region`.
    fn takes_rect(&self, of_region: u32) -> bool {
        let is_room = of_region < RECTS && self.rects.load(Relaxed) < RECTS_IN_ALL;
        if is_room {
            self.most_rects.fetch_max(self.rects.fetch_add(1, Relaxed) + 1, Relaxed);
        }
        is_room
    }
}

/// When the desktop's own memory was last looked at (`weigh`).
pub struct Weighed {
    next: Instant,
    has_ended: bool,
    is_told: bool,
}

impl Default for Weighed {
    fn default() -> Self {
        Weighed { next: Instant::now(), has_ended: false, is_told: false }
    }
}

/// What the desktop's own memory, `has`, says with `most` as its mark.
#[derive(Debug, PartialEq, Eq)]
enum Weight {
    Fine,
    /// It is past the mark. The app that made it grow, by its place among them, and by how much. None: it is no
    /// app's doing, and to end one would not help.
    TooMuch(Option<(usize, u64)>),
}

/// The one that grew most since the desktop was last under half of the mark, so that it is the same whether it grew
/// at once or slowly, and if that is a large part of the mark. One that has what it had then is never named,
/// however much that is. One that came later had nothing.
fn judge(has: u64, most: u64, apps: &[&Share]) -> Weight {
    if has <= most {
        if has <= most / 2 {
            apps.iter().for_each(|a| a.before.store(a.weight(), Relaxed));
        }
        return Weight::Fine;
    }
    let grew = apps.iter().map(|a| a.weight().saturating_sub(a.before.load(Relaxed))).enumerate();
    Weight::TooMuch(grew.filter(|(_, by)| *by >= most / 8).max_by_key(|(_, by)| *by))
}

/// This process's own memory, without what it shares with the apps.
fn own_memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|l| l.strip_prefix("RssAnon:"))?;
    line.split_whitespace().next()?.parse::<u64>().ok().map(|kb| kb << 10)
}

fn heavy_here() -> u64 {
    static MOST: OnceLock<u64> = OnceLock::new();
    *MOST.get_or_init(|| test_hooks::parsed::<u64>(Hook::HeavyMb).map_or_else(|| HEAVY.min(memory() / 2), |mb| mb << 20))
}

/// The regions that have a rectangle, how many, and whose they are.
#[derive(Default)]
pub struct Regions(HashMap<ObjectId, (u32, Arc<Share>)>);

impl Regions {
    pub fn gone(&mut self, region: &ObjectId) {
        if let Some((n, share)) = self.0.remove(region) {
            share.rects.fetch_sub(n, Relaxed);
        }
    }
}

fn peer_of(client: &Client) -> Option<&Arc<Peer>> {
    client.get_data::<ClientState>()?.peer.as_ref()
}

/// The most bytes of pictures, of a computer with `memory`.
fn pictures_most(memory: u64) -> u64 {
    PICTURES.min(memory / 4)
}

/// That for this computer, or what the check says.
fn pictures_here() -> u64 {
    static MOST: OnceLock<u64> = OnceLock::new();
    *MOST.get_or_init(|| test_hooks::parsed::<u64>(Hook::PicturesMb).map_or_else(|| pictures_most(memory()), |mb| mb << 20))
}

/// What the computer has.
fn memory() -> u64 {
    // SAFETY: plain questions about the system.
    let (pages, size) = unsafe { (libc::sysconf(libc::_SC_PHYS_PAGES), libc::sysconf(libc::_SC_PAGESIZE)) };
    u64::try_from(pages).unwrap_or(0).saturating_mul(u64::try_from(size).unwrap_or(0))
}

/// The bytes a surface's picture takes with us: none for one of the graphics card's.
fn picture_bytes(surface: &SurfaceData) -> u64 {
    let state = surface.data_map.get::<RendererSurfaceStateUserData>();
    let buffer = state.and_then(|s| s.lock().unwrap_or_else(PoisonError::into_inner).buffer().cloned());
    let bytes = buffer.and_then(|b| with_buffer_contents(&b, |_, _, d| d.stride.max(0) as u64 * d.height.max(0) as u64).ok());
    bytes.unwrap_or(0)
}

impl Comp {
    /// After each request that comes to us.
    pub fn asked(&mut self, client: &Client) {
        let Some(peer) = peer_of(client) else { return };
        if peer.share.is_due() {
            let peer = peer.clone();
            self.look_at(&peer, self.connections_of(&peer));
        }
    }

    /// At the end of a turn of the clients'.
    pub fn look_at_all(&mut self) {
        if self.shares_looked.elapsed() < ALL {
            return;
        }
        self.shares_looked = Instant::now();
        self.look_at_everyone();
    }

    /// Everyone who is within their limits, and whether that is all: those who are not are ended.
    fn look_at_everyone(&mut self) -> (Vec<Arc<Peer>>, bool) {
        let everyone = self.everyone();
        let there = everyone.len();
        let within: Vec<_> = everyone.into_iter().filter_map(|(peer, connections)| self.look_at(&peer, connections).then_some(peer)).collect();
        let is_all = within.len() == there;
        (within, is_all)
    }

    /// The last guard, also at the end of a turn: each app within its limits, they may still be too much
    /// together. The desktop's own programs are no app here.
    pub fn weigh(&mut self) {
        let now = Instant::now();
        if now < self.weighed.next {
            return;
        }
        self.weighed.next = now + WEIGH;
        if std::mem::take(&mut self.weighed.has_ended) {
            // SAFETY: gives the system back what is free, and touches nothing else.
            unsafe { libc::malloc_trim(0) };
        }
        let (has, most) = (own_memory().unwrap_or(0), heavy_here());
        let (peers, is_all) = if has > most { self.look_at_everyone() } else { (self.peers.all(), true) };
        if !is_all {
            // Without that one it may be enough.
            self.weighed.has_ended = true;
            self.weighed.next = now + GOES;
            return;
        }
        let shares: Vec<&Share> = peers.iter().map(|p| &*p.share).collect();
        match judge(has, most, &shares) {
            Weight::Fine => self.weighed.is_told = false,
            Weight::TooMuch(Some((i, by))) => {
                self.end_app(&peers[i], &format!("the desktop has {} MB, and grew by about {} MB for this", has >> 20, by >> 20));
                self.weighed.has_ended = true;
                self.weighed.next = now + GOES;
            }
            Weight::TooMuch(None) if !std::mem::replace(&mut self.weighed.is_told, true) => {
                tracing::warn!("the desktop has {} MB, and no app made it grow", has >> 20);
            }
            Weight::TooMuch(None) => {}
        }
    }

    /// Whether it is within its limits; else it is ended.
    fn look_at(&mut self, peer: &Arc<Peer>, connections: Vec<ClientId>) -> bool {
        let mut has = Has::default();
        for id in connections {
            let _ = self.dh.backend_handle().with_all_objects_for(id, |o| has.add(o.interface().name));
        }
        peer.share.seen(has);
        let why = has.too_many();
        if let Some(why) = &why {
            self.end_app(peer, why);
        }
        why.is_none()
    }

    /// Ends every connection of an app that has gone past a limit. Asked again in the same request, as by a
    /// commit that brings many surfaces', there is none any more, and nothing more is said.
    fn end_app(&mut self, peer: &Arc<Peer>, why: &str) {
        let ids = self.connections_of(peer);
        if ids.is_empty() {
            return;
        }
        tracing::warn!("{peer}: {why}: disconnected");
        for id in ids {
            crate::clients::end(self, &id, why);
        }
    }

    /// Whether a region takes one more rectangle.
    pub fn region_takes(&mut self, client: &Client, region: ObjectId) -> bool {
        let Some(peer) = peer_of(client) else { return true };
        let (n, share) = self.regions.0.entry(region).or_insert_with(|| (0, peer.share.clone()));
        if share.takes_rect(*n) {
            *n += 1;
            return true;
        }
        if !share.told.swap(true, Relaxed) {
            tracing::warn!("{peer}: a region with more than {RECTS} rectangles, or more than {RECTS_IN_ALL} in all: the rest is not taken");
        }
        false
    }

    /// A surface is made.
    pub fn surface_counts(&self, surface: &WlSurface) {
        let Some(share) = surface.client().and_then(|c| peer_of(&c).map(|p| p.share.clone())) else { return };
        with_states(surface, |s| s.data_map.insert_if_missing_threadsafe(|| Part { share, waits: AtomicU32::new(0), pictures: AtomicU64::new(0) }));
    }

    /// Before a surface's commit: it may wait, until `commit_taken`.
    pub fn commit_asked(&mut self, surface: &WlSurface) {
        with_states(surface, |s| s.cached_state.get::<Commits>().pending().0 = 1);
        let waits = part(surface, |p| {
            p.waits.fetch_add(1, Relaxed);
            let waits = p.share.waits.fetch_add(1, Relaxed) + 1;
            p.share.most_waits.fetch_max(waits, Relaxed);
            waits
        });
        if waits.is_some_and(|n| n > WAITS)
            && let Some(peer) = surface.client().and_then(|c| peer_of(&c).cloned())
        {
            self.end_app(&peer, &format!("more than {WAITS} of its commits wait"));
        }
    }

    /// A surface's commit is taken in, with those that the library put together with it. Others may wait still.
    pub fn commit_taken(&mut self, surface: &WlSurface) {
        with_states(surface, |s| {
            let commits = std::mem::take(s.cached_state.get::<Commits>().current()).0;
            if let Some(p) = s.data_map.get::<Part>() {
                p.taken(commits);
            }
        });
        // As the library takes the pictures in: the whole tree's, and none by a commit of a part that follows its
        // window's, which comes before that one.
        if is_sync_subsurface(surface) {
            return;
        }
        let mut all = 0;
        let count = |_: &WlSurface, states: &SurfaceData, _: &()| {
            if let Some(p) = states.data_map.get::<Part>() {
                all = p.shows(picture_bytes(states));
            }
        };
        with_surface_tree_upward(surface, (), |_, _, _| TraversalAction::DoChildren(()), count, |_, _, _| true);
        let most = pictures_here();
        if all > most
            && let Some(peer) = surface.client().and_then(|c| peer_of(&c).cloned())
        {
            self.end_app(&peer, &format!("its pictures in shared memory come to more than {} MB", most >> 20));
        }
    }

    /// The surface has gone, by its request or with its client.
    pub fn surface_uncounts(&self, surface: &WlSurface) {
        part(surface, |p| {
            p.share.waits.fetch_sub(p.waits.swap(0, Relaxed), Relaxed);
            p.share.pictures.fetch_sub(p.pictures.swap(0, Relaxed), Relaxed);
        });
    }

    /// For the check, and for what real apps have: each app's numbers.
    pub fn shares_report(&mut self) -> serde_json::Value {
        let (peers, _) = self.look_at_everyone();
        let of = |p: &Arc<Peer>| {
            let s = &p.share;
            let [objects, surfaces, windows] = [0, 1, 2].map(|i| s.most[i].load(Relaxed));
            serde_json::json!({
                "who": p.to_string(), "waits": s.waits.load(Relaxed), "rects": s.rects.load(Relaxed), "pictures": s.pictures.load(Relaxed),
                "most": {"objects": objects, "surfaces": surfaces, "windows": windows, "waits": s.most_waits.load(Relaxed), "rects": s.most_rects.load(Relaxed), "pictures": s.most_pictures.load(Relaxed)},
            })
        };
        peers.iter().map(of).collect()
    }
}

fn part<T>(surface: &WlSurface, f: impl FnOnce(&Part) -> T) -> Option<T> {
    with_states(surface, |s| s.data_map.get::<Part>().map(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_limit_that_is_passed_is_named() {
        let has = |objects, surfaces, windows| Has { objects, surfaces, windows }.too_many();
        assert_eq!(has(OBJECTS, SURFACES, WINDOWS), None, "as many as there may be");
        assert!(has(OBJECTS + 1, 0, 0).unwrap().contains("objects"));
        assert!(has(OBJECTS + 1, SURFACES + 1, 0).unwrap().contains("surfaces"));
        assert!(has(OBJECTS + 1, SURFACES + 1, WINDOWS + 1).unwrap().contains("windows"));
    }

    /// An app whose pictures come to that.
    fn weighs(share: &Share, bytes: u64) {
        share.pictures.store(bytes, Relaxed);
    }

    #[test]
    fn the_app_that_made_the_desktop_grow_is_named_and_no_other() {
        let [all_day, slow, small] = [0; 3].map(|_| Share::default());
        let apps = [&all_day, &slow, &small];
        weighs(&all_day, 300);
        weighs(&slow, 20);
        assert_eq!(judge(400, 800, &apps), Weight::Fine);
        // A little at each look, and none of these is a jump.
        for more in 1..=40 {
            weighs(&slow, 20 + more * 10);
            assert_eq!(judge(400 + more * 10, 800, &apps), Weight::Fine);
        }
        weighs(&small, 99);
        assert_eq!(judge(900, 800, &apps), Weight::TooMuch(Some((1, 400))), "it grew most, and is the heaviest by now");
        weighs(&slow, 200);
        assert_eq!(judge(900, 800, &apps), Weight::TooMuch(Some((1, 180))), "also with less than one that was there all day");
        weighs(&slow, 0);
        assert_eq!(judge(900, 800, &apps), Weight::TooMuch(None), "neither who has what it had, nor who grew by a little");
    }

    #[test]
    fn what_an_app_had_is_known_again_once_the_desktop_is_light() {
        let app = Share::default();
        weighs(&app, 300);
        assert_eq!(judge(900, 800, &[&app]), Weight::TooMuch(Some((0, 300))), "it came since");
        assert_eq!(judge(401, 800, &[&app]), Weight::Fine);
        assert_eq!(judge(900, 800, &[&app]), Weight::TooMuch(Some((0, 300))), "over half of the mark is not light");
        assert_eq!(judge(400, 800, &[&app]), Weight::Fine);
        assert_eq!(judge(900, 800, &[&app]), Weight::TooMuch(None));
        assert_eq!(judge(900, 800, &[]), Weight::TooMuch(None));
    }

    /// As the library puts the states of a surface together: some are taken in, and others wait behind them.
    #[test]
    fn a_commit_counts_until_it_is_taken_in() {
        let dh = smithay::reexports::wayland_server::Display::<Comp>::new().unwrap().handle();
        let part = Part { share: Arc::default(), waits: AtomicU32::new(5), pictures: AtomicU64::new(0) };
        part.share.waits.store(7, Relaxed);
        let mut asked = Commits::default();
        let [first, second, _third] = [0; 3].map(|_| {
            asked.0 = 1;
            asked.commit(&dh)
        });
        assert_eq!(asked.0, 0);
        let mut now = Commits::default();
        first.merge_into(&mut now, &dh);
        second.merge_into(&mut now, &dh);
        part.taken(now.0);
        assert_eq!((part.waits.load(Relaxed), part.share.waits.load(Relaxed)), (3, 5));
    }

    #[test]
    fn what_is_a_window_and_what_is_not() {
        let mut has = Has::default();
        ["wl_surface", "xdg_surface", "xdg_toplevel", "wl_surface", "zwlr_layer_surface_v1", "wl_callback"].into_iter().for_each(|i| has.add(i));
        assert_eq!(has, Has { objects: 6, surfaces: 2, windows: 2 });
    }

    /// A look goes over every object: it comes the later the more there are, and never so late that
    /// many more than the limit are made between two.
    #[test]
    fn a_look_costs_a_request_the_same() {
        let share = Share::default();
        assert_eq!((1..=LOOK).filter(|_| share.is_due()).count(), 1);
        share.seen(Has { objects: 40_000, ..Has::default() });
        assert_eq!((1..20_000).filter(|_| share.is_due()).count(), 0);
        assert!(share.is_due());
        share.seen(Has { objects: 3, ..Has::default() });
        assert_eq!((1..LOOK).filter(|_| share.is_due()).count(), 0);
        assert!(share.is_due());
        assert!(Has { objects: OBJECTS, ..Has::default() }.next() <= OBJECTS / 2);
    }

    #[test]
    fn a_region_is_full_and_so_is_an_app() {
        let share = Arc::new(Share::default());
        assert!(share.takes_rect(RECTS - 1));
        assert!(!share.takes_rect(RECTS));
        assert_eq!(share.rects.load(Relaxed), 1, "one not taken is not counted");
        share.rects.store(RECTS_IN_ALL, Relaxed);
        assert!(!share.takes_rect(0));
        share.rects.store(7, Relaxed);
        share.rects.fetch_sub(7, Relaxed);
        assert!(share.takes_rect(0), "room again once a region has gone");
    }

    #[test]
    fn a_small_computer_has_less_room_for_pictures() {
        assert_eq!(pictures_most(4 << 30), 1 << 30);
        assert_eq!(pictures_most(64 << 30), PICTURES);
    }
}
