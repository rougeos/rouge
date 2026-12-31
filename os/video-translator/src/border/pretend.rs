//! The calls of `kernel` with no kernel behind them, for the tests of what makes these calls: a
//! decoder that finishes, damages, refuses or says nothing, as the test sets it, and counts what it
//! was asked. It decodes nothing.
use super::kernel_abi::{PIX_HEVC_SLICE, PIX_NV12};
use super::plain::Shared;
use crate::formats::{Ability, Control};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io::{Error, ErrorKind, Result};
use std::os::fd::{BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

pub use super::kernel::{Done, Layout, Memory, Side};

/// What the decoder does, and what it saw. A picture is named by its place in its film, from 1.
#[derive(Default)]
pub struct Plan {
    pub controls: BTreeMap<u32, Ability>,
    pub pixel_formats: Vec<u32>,
    /// The bytes in a buffer for the film's data.
    pub room: u32,
    /// It takes everything and gives nothing back.
    pub is_silent: bool,
    /// How often it is asked for a picture that is done until it hands it over.
    pub late: u32,
    /// The pictures that come back damaged.
    pub damaged: BTreeSet<u64>,
    /// Those of which only the data comes back so.
    pub unread: BTreeSet<u64>,
    /// How many requests it still refuses for their controls.
    pub refuses: u32,
    /// How often it still says that a request is busy when it is to be emptied.
    pub busy: u32,

    /// Called once, when the next request goes out.
    pub meanwhile: Option<Box<dyn FnOnce() + Send>>,

    /// How often a film was opened, not counting what only asks or makes a picture's memory.
    pub films: u32,
    pub media: u32,
    /// The pictures that it had not handed over when its film was closed.
    pub cut_off: u32,
    /// The bytes that it was asked to have room for, the last time.
    pub asked_room: u32,
    /// Requests that were waited for after they were called busy.
    pub waited: u32,
}

/// The test's hold on the decoder.
#[derive(Clone)]
pub struct Pretend {
    pub path: PathBuf,
    plan: Arc<Mutex<Plan>>,
}

static ALL: Mutex<Vec<Pretend>> = Mutex::new(Vec::new());

fn hold<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(|it| it.into_inner())
}

fn named(path: &Path) -> Option<Arc<Mutex<Plan>>> {
    let all = hold(&ALL);
    all.iter().find(|it| it.path == path).map(|it| it.plan.clone())
}

impl Pretend {
    pub fn new(controls: BTreeMap<u32, Ability>) -> Pretend {
        let mut all = hold(&ALL);
        let made = Pretend {
            path: format!("/pretend/{}", all.len()).into(),
            plan: Arc::new(Mutex::new(Plan {
                controls,
                pixel_formats: vec![PIX_HEVC_SLICE],
                room: 4096,
                ..Plan::default()
            })),
        };
        all.push(made.clone());
        made
    }
    pub fn plan(&self) -> MutexGuard<'_, Plan> {
        hold(&self.plan)
    }
}

/// What one opening has in hand.
#[derive(Default)]
struct Work {
    film: Layout,
    data_done: VecDeque<Done>,
    /// Decoded, and the count of its place in the film.
    pictures_done: VecDeque<u64>,
    /// The places that wait for a picture.
    places: VecDeque<u32>,
    /// How often it was asked for the next picture.
    asked: u32,
    /// Pictures begun and not handed over.
    under_way: BTreeSet<u64>,
}

pub struct Video {
    plan: Arc<Mutex<Plan>>,
    work: Arc<Mutex<Work>>,
}

fn no(kind: ErrorKind) -> Error {
    Error::new(kind, "the pretend decoder says no")
}

impl Video {
    pub fn open(path: &Path) -> Result<Video> {
        Ok(Video {
            plan: named(path).ok_or(no(ErrorKind::Unsupported))?,
            work: Arc::default(),
        })
    }
    pub fn formats(&self, _: Side) -> Vec<u32> {
        hold(&self.plan).pixel_formats.clone()
    }
    pub fn layout(&self, _: Side) -> Result<Layout> {
        let Layout { width, height, .. } = hold(&self.work).film;
        self.set_layout(
            Side::Pictures,
            &Layout {
                width,
                height,
                pixel_format: PIX_NV12,
                ..Layout::default()
            },
        )
    }
    pub fn set_layout(&self, side: Side, wanted: &Layout) -> Result<Layout> {
        let mut layout = Layout {
            is_whole: true,
            ..*wanted
        };
        if side == Side::Film {
            let mut plan = hold(&self.plan);
            plan.asked_room = wanted.size;
            layout.size = plan.room;
            hold(&self.work).film = layout;
        } else {
            layout.pitch = wanted.width * if wanted.pixel_format == PIX_NV12 { 1 } else { 2 };
            layout.size = layout.pitch * wanted.height / 2 * 3;
        }
        Ok(layout)
    }
    pub fn abilities(&self, _: &[u32]) -> BTreeMap<u32, Ability> {
        hold(&self.plan).controls.clone()
    }
    pub fn set(&self, _: &[Control], request: Option<&Request>) -> Result<()> {
        let mut plan = hold(&self.plan);
        // Those of a film's opening are in a request that has never been emptied.
        if plan.refuses > 0 && request.is_some_and(|it| hold(&it.state).is_renewed) {
            plan.refuses -= 1;
            return Err(no(ErrorKind::InvalidInput));
        }
        Ok(())
    }
    pub fn reserve(&self, _: Side, _: Memory, count: u32) -> Result<u32> {
        Ok(count)
    }
    pub fn stream(&self, side: Side, is_on: bool) -> Result<()> {
        hold(&self.plan).films += (is_on && side == Side::Film) as u32;
        Ok(())
    }
    pub fn export(&self, _: u32) -> Result<OwnedFd> {
        Ok(std::fs::File::open("/dev/null")?.into())
    }
    pub fn map(&self, _: u32) -> Result<Mapped> {
        Mapped::new(hold(&self.work).film.size as usize)
    }
    pub fn queue_film(&self, index: u32, _: u32, time: u64, more: bool, request: &Request) -> Result<()> {
        let picture = time / 1000;
        hold(&self.work).under_way.insert(picture);
        hold(&request.state).sent = Some(Sent {
            work: self.work.clone(),
            index,
            picture,
            is_last: !more,
        });
        Ok(())
    }
    pub fn queue_picture(&self, index: u32, _: BorrowedFd, _: u32) -> Result<()> {
        hold(&self.work).places.push_back(index);
        Ok(())
    }
    pub fn take(&self, side: Side, _: Memory) -> Result<Option<Done>> {
        let plan = hold(&self.plan);
        let work = &mut *hold(&self.work);
        if side == Side::Film {
            return Ok(work.data_done.pop_front());
        }
        if work.pictures_done.is_empty() || work.places.is_empty() {
            return Ok(None);
        }
        work.asked += 1;
        if work.asked <= plan.late {
            return Ok(None);
        }
        work.asked = 0;
        let picture = work.pictures_done.pop_front().unwrap_or_default();
        work.under_way.remove(&picture);
        Ok(work.places.pop_front().map(|index| Done {
            index,
            is_broken: plan.damaged.contains(&picture),
        }))
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        hold(&self.plan).cut_off += hold(&self.work).under_way.len() as u32;
    }
}

pub struct Media(Arc<Mutex<Plan>>);

impl Media {
    /// A file that is no pretend decoder's opens too, as /dev/null does.
    pub fn open(path: &Path) -> Result<Media> {
        let plan = named(path).unwrap_or_default();
        hold(&plan).media += 1;
        Ok(Media(plan))
    }
    pub fn request(&self) -> Result<Request> {
        Ok(Request {
            plan: self.0.clone(),
            state: Mutex::default(),
        })
    }
}

struct Sent {
    work: Arc<Mutex<Work>>,
    index: u32,
    picture: u64,
    is_last: bool,
}

#[derive(Default)]
struct Asked {
    is_renewed: bool,
    is_busy: bool,
    is_done: bool,
    sent: Option<Sent>,
}

pub struct Request {
    plan: Arc<Mutex<Plan>>,
    state: Mutex<Asked>,
}

impl Request {
    pub fn queue(&self) -> Result<()> {
        let meanwhile = hold(&self.plan).meanwhile.take();
        if let Some(it) = meanwhile {
            it();
        }
        let plan = hold(&self.plan);
        let mut state = hold(&self.state);
        let sent = state.sent.take().ok_or(no(ErrorKind::NotFound))?;
        if plan.is_silent {
            return Ok(());
        }
        state.is_done = true;
        let mut work = hold(&sent.work);
        work.data_done.push_back(Done {
            index: sent.index,
            is_broken: plan.unread.contains(&sent.picture),
        });
        if sent.is_last {
            work.pictures_done.push_back(sent.picture);
        }
        Ok(())
    }
    pub fn renew(&self) -> Result<()> {
        let mut plan = hold(&self.plan);
        let mut state = hold(&self.state);
        if plan.busy > 0 {
            plan.busy -= 1;
            (state.is_busy, state.is_done) = (true, true);
            return Err(no(ErrorKind::ResourceBusy));
        }
        *state = Asked {
            is_renewed: true,
            ..Asked::default()
        };
        Ok(())
    }
    pub fn wait(&self, until: Instant) -> Result<bool> {
        let (is_done, is_busy) = {
            let mut state = hold(&self.state);
            (state.is_done, std::mem::take(&mut state.is_busy))
        };
        hold(&self.plan).waited += is_busy as u32;
        if !is_done {
            std::thread::sleep(until.saturating_duration_since(Instant::now()));
        }
        Ok(is_done)
    }
}

pub struct Mapped(Shared);

impl Mapped {
    fn new(size: usize) -> Result<Mapped> {
        Shared::new(size).map(Mapped).ok_or(no(ErrorKind::OutOfMemory))
    }
    pub fn picture(_: BorrowedFd, size: usize) -> Result<Mapped> {
        Mapped::new(size)
    }
    pub fn pointer(&self) -> *mut u8 {
        self.0.pointer()
    }
    #[must_use]
    pub fn copy_in(&mut self, at: usize, from: &[u8]) -> bool {
        // SAFETY: a slice of ours, which is other memory than the box.
        unsafe { self.0.copy_in(at, from.as_ptr(), from.len()) }
    }
    #[must_use]
    pub fn copy_to(&self, at: usize, to: &Shared, to_at: usize, size: usize) -> bool {
        let all = self.0.copy_out();
        let part = at.checked_add(size).and_then(|end| all.get(at..end));
        // SAFETY: as above.
        part.is_some_and(|it| unsafe { to.copy_in(to_at, it.as_ptr(), size) })
    }
}

pub fn sync(_: BorrowedFd, _: bool) -> Result<()> {
    Ok(())
}
