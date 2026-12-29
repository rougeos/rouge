//! Video files for JavaScript (docs/video.md): a video is shown in a surface element
//! (`<surface source=NAME>`), and these calls drive the player behind it (crates/video).
//!
//! Each open video has a thread of its own, which has the player and does what JavaScript asks, in
//! order: opening a file, loading GStreamer and closing all take their time there and never on
//! JavaScript's thread. JavaScript is only told that there is news, and reads it when it gets to it
//! (`video_hear`). Nothing that the player calls waits for JavaScript, so that closing cannot lock up.
//!
//! The player is Linux's: elsewhere every file is `unsupported`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use kit_core::backend::Backend;
use kit_core::surface::SurfaceHost;
use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;

use crate::backend;

/// What an app sees of a video.
#[napi(object)]
#[derive(Clone, PartialEq)]
pub struct VideoNow {
    /// `opening`, `ready`, `ended`, `unsupported`, `unreadable` or `busy`.
    pub state: String,
    pub is_playing: bool,
    /// In seconds, once ready and if the file says.
    pub duration: Option<f64>,
    /// In seconds.
    pub position: f64,
}

/// What a video's thread is asked, and what its player tells it.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
enum Ask {
    Play,
    Pause,
    Seek(f64),
    #[cfg(target_os = "linux")]
    Told(kit_video::State),
    Close,
}

struct Shown {
    /// The name of its surface.
    source: String,
    asks: Sender<Ask>,
    now: Arc<Mutex<VideoNow>>,
}

/// What a video's thread says of it.
struct News {
    now: Arc<Mutex<VideoNow>>,
    wake: Box<dyn Fn() + Send>,
}

#[cfg(target_os = "linux")]
impl News {
    fn get(&self) -> VideoNow {
        self.now.lock().unwrap().clone()
    }

    fn say(&self, change: impl FnOnce(&mut VideoNow)) {
        let is_news = {
            let mut now = self.now.lock().unwrap();
            let before = now.clone();
            change(&mut now);
            *now != before
        };
        if is_news {
            (self.wake)();
        }
    }
}

/// By the number that JavaScript knows it by.
static VIDEOS: Mutex<BTreeMap<u32, Arc<Shown>>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicU32 = AtomicU32::new(1);

fn ask(id: u32, what: Ask) {
    if let Some(video) = VIDEOS.lock().unwrap().get(&id) {
        // Its thread is there until it is asked to close.
        let _ = video.asks.send(what);
    }
}

/// Opens the file at `path`, paused, drawing into the surface `source`. `on_news` is called when
/// there is something new to hear. A path whose name is not UTF-8 comes as its bytes.
#[napi]
pub fn video_open(source: String, path: Either<String, Buffer>, on_news: Function<(), ()>) -> Result<u32> {
    let tell: ThreadsafeFunction<(), (), (), Status, false> = on_news.build_threadsafe_function().callee_handled::<false>().build()?;
    let path = PathBuf::from(match path {
        Either::A(text) => OsString::from(text),
        Either::B(bytes) => OsString::from_vec(bytes.to_vec()),
    });
    // Asked for here, before any `video_close` can forget it: asked for later it would be made again.
    let host = backend().surface(&source).map_err(Error::from_reason)?;
    let now = Arc::new(Mutex::new(VideoNow { state: "opening".to_string(), is_playing: false, duration: None, position: 0.0 }));
    let news = News {
        now: now.clone(),
        wake: Box::new(move || {
            tell.call((), ThreadsafeFunctionCallMode::NonBlocking);
        }),
    };
    let (asks, asked) = channel();
    let told = asks.clone();
    std::thread::Builder::new()
        .name("kit-video-app".to_string())
        .spawn(move || run(path, host, asked, told, news))
        .map_err(|e| Error::from_reason(e.to_string()))?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    VIDEOS.lock().unwrap().insert(id, Arc::new(Shown { source, asks, now }));
    Ok(id)
}

/// How the video is now. Nothing for one that was closed.
#[napi]
pub fn video_hear(id: u32) -> Option<VideoNow> {
    VIDEOS.lock().unwrap().get(&id).map(|v| v.now.lock().unwrap().clone())
}

/// From the end, it begins again.
#[napi]
pub fn video_play(id: u32) {
    ask(id, Ask::Play)
}

#[napi]
pub fn video_pause(id: u32) {
    ask(id, Ask::Pause)
}

#[napi]
pub fn video_seek(id: u32, seconds: f64) {
    ask(id, Ask::Seek(seconds))
}

/// Ends it: the sound stops, and the file is let go.
#[napi]
pub fn video_close(id: u32) {
    let closed = VIDEOS.lock().unwrap().remove(&id);
    if let Some(closed) = closed {
        let _ = closed.asks.send(Ask::Close);
        backend().drop_surface(&closed.source);
    }
}

#[cfg(not(target_os = "linux"))]
fn run(_path: PathBuf, _host: Arc<dyn SurfaceHost>, asked: Receiver<Ask>, _told: Sender<Ask>, news: News) {
    news.now.lock().unwrap().state = "unsupported".to_string();
    (news.wake)();
    while asked.recv().is_ok_and(|ask| !matches!(ask, Ask::Close)) {}
}

#[cfg(target_os = "linux")]
use linux::run;

#[cfg(target_os = "linux")]
mod linux {
    use std::fs::{File, OpenOptions};
    use std::os::unix::fs::OpenOptionsExt;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    use kit_core::surface::{Input, SurfaceClient, SurfaceSize};
    use kit_video::{Player, State};

    use super::*;

    /// How often a playing video says where it is.
    const POSITION: Duration = Duration::from_millis(250);

    /// The surface's client: pictures alone, at whatever size the file has.
    struct Film;

    impl SurfaceClient for Film {
        fn resized(&self, _size: SurfaceSize) {}
        fn input(&self, _input: Input) {}
        fn takes_keys(&self) -> bool {
            false
        }
        fn is_picture_only(&self) -> bool {
            true
        }
    }

    /// A file only: a pipe or a device may never answer, or never end.
    fn file(path: &std::path::Path) -> std::io::Result<File> {
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path)?;
        if file.metadata()?.is_file() { Ok(file) } else { Err(std::io::ErrorKind::InvalidInput.into()) }
    }

    fn open(path: &std::path::Path, host: Arc<dyn SurfaceHost>, told: Sender<Ask>) -> std::result::Result<Player, &'static str> {
        let file = file(path).map_err(|_| "unreadable")?;
        let hold = host.attach(Arc::new(Film));
        let told = move |state| {
            let _ = told.send(Ask::Told(state));
        };
        Player::open(file, hold, told).map_err(|e| {
            eprintln!("kit: video: {e}");
            "unsupported"
        })
    }

    /// A video's thread, until it is asked to close. The player is dropped here, which stops the sound and
    /// closes the file.
    pub(super) fn run(path: PathBuf, host: Arc<dyn SurfaceHost>, asked: Receiver<Ask>, told: Sender<Ask>, news: News) {
        let mut player = match open(&path, host, told) {
            Ok(player) => Some(player),
            Err(state) => {
                news.say(|now| now.state = state.to_string());
                None
            }
        };
        // A place that was asked for before there was anything to go to.
        let mut wanted = None;
        loop {
            let ask = if news.get().is_playing {
                match asked.recv_timeout(POSITION) {
                    Ok(ask) => Some(ask),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                match asked.recv() {
                    Ok(ask) => Some(ask),
                    Err(_) => return,
                }
            };
            if matches!(ask, Some(Ask::Close)) {
                return;
            }
            let Some(open) = &player else { continue };
            let now = news.get();
            let sought = |seconds: f64| {
                let at = seconds.clamp(0.0, now.duration.unwrap_or(f64::MAX));
                open.seek(at);
                news.say(|now| now.position = at);
            };
            match ask {
                None => {
                    if let (true, Some(at)) = (now.state == "ready", open.position()) {
                        news.say(|now| now.position = at);
                    }
                }
                Some(Ask::Play) => {
                    if now.state == "ended" {
                        sought(0.0);
                    }
                    open.play();
                    news.say(|now| now.is_playing = true);
                }
                Some(Ask::Pause) => {
                    open.pause();
                    let at = open.position().filter(|_| now.state == "ready");
                    news.say(|now| {
                        now.is_playing = false;
                        now.position = at.unwrap_or(now.position);
                    });
                }
                Some(Ask::Seek(seconds)) if seconds.is_finite() => {
                    if now.state == "opening" {
                        wanted = Some(seconds);
                    } else {
                        sought(seconds);
                    }
                }
                Some(Ask::Seek(_) | Ask::Close) => {}
                Some(Ask::Told(State::Opening)) => {}
                Some(Ask::Told(State::Ready)) => {
                    let duration = open.duration();
                    news.say(|now| {
                        now.state = "ready".to_string();
                        now.duration = duration;
                    });
                    if let Some(seconds) = wanted.take() {
                        let at = seconds.clamp(0.0, duration.unwrap_or(f64::MAX));
                        open.seek(at);
                        news.say(|now| now.position = at);
                    }
                }
                Some(Ask::Told(State::Ended)) => news.say(|now| {
                    now.state = "ended".to_string();
                    now.is_playing = false;
                    now.position = now.duration.unwrap_or(now.position);
                }),
                Some(Ask::Told(failed @ (State::Unsupported | State::Unreadable | State::Busy))) => {
                    // Nothing more is played: the file is let go at once.
                    player = None;
                    news.say(|now| {
                        now.state = match failed {
                            State::Unsupported => "unsupported",
                            State::Busy => "busy",
                            _ => "unreadable",
                        }
                        .to_string();
                        now.is_playing = false;
                    });
                }
            }
        }
    }
}
