//! Plays a video file into a surface, with the system's GStreamer (docs/proposals/video-playback.md).
//!
//! Nothing of GStreamer is loaded until the first [`Player::open`]. GStreamer keeps sound and picture
//! together by the clock of the sound output; where no sound can be played, the system's clock paces
//! the pictures. Pictures go to the surface from its own threads: a video chip's as the dmabufs that
//! the decoder made, the others in memory as NV12 ([`chip`], [`form`]). What may decode them is
//! [`decoders::ALLOWED`]. H.264 and H.265 that no chip takes, and AAC, go to the system's decoder, a
//! program apart ([`system`], [`service`]).
//!
//! Linux only: elsewhere this crate is empty.
#![cfg(target_os = "linux")]

mod chip;
mod decoders;
mod form;
mod gst;
mod picture;
mod service;
mod system;

use std::ffi::{CStr, CString, c_void};
use std::fs::File;
use std::io::{Seek as _, SeekFrom};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use gst::{Gst, Ptr};
use kit_core::surface::{Alpha, Form, Frame, FrameHandle, Layer, PixelShape, SurfaceHold, Turn};

/// Where a file is, as far as the player can say. Whether it plays or is paused is the caller's doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Opening,
    /// The first picture is shown, and the duration known.
    Ready,
    /// The end was reached. The player is paused there; a seek makes it `Ready` again.
    Ended,
    /// No kind of file, picture or sound that [`decoders::ALLOWED`] plays.
    Unsupported,
    /// The app's share of the system's decoder is in use. Opened anew once another video is closed, the
    /// file plays.
    Busy,
    /// The file could not be read, or is broken.
    Unreadable,
}

/// How a file is decoded, for the checks and for a look at a machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Way {
    /// The element that makes the pictures: `vp9dec`, `vah264dec`, or `system` for the system's
    /// decoder.
    pub decoder: String,
    /// The pictures are the video chip's dmabufs, and no processor copies them.
    pub is_dmabuf: bool,
}

/// The sound as it falls due, for the checks: mono samples and their rate.
pub type Heard = Box<dyn Fn(&[f32], u32) + Send + Sync>;

/// For the checks, on a machine without a video chip: the chip's way is taken for any decoder, its sink
/// taking `caps`. Set before a file is opened.
#[cfg(feature = "test-hooks")]
pub fn take_chip_way(caps: Option<&'static CStr>) {
    *AS_CHIPS.lock().unwrap() = caps;
}

#[cfg(feature = "test-hooks")]
static AS_CHIPS: Mutex<Option<&CStr>> = Mutex::new(None);

/// For the checks: where the system's decoder is asked, in place of the person's socket.
#[cfg(feature = "test-hooks")]
pub fn use_decoder_socket(path: Option<PathBuf>) {
    *DECODER_SOCKET.lock().unwrap() = path;
}

#[cfg(feature = "test-hooks")]
static DECODER_SOCKET: Mutex<Option<PathBuf>> = Mutex::new(None);

/// For the checks, on a machine without a video chip: `factory` is taken as a chip's decoder of H.264
/// and H.265. Set before a file is opened.
#[cfg(feature = "test-hooks")]
pub fn pretend_chip(factory: Option<&'static str>) {
    *PRETENDED.lock().unwrap() = factory;
}

#[cfg(feature = "test-hooks")]
static PRETENDED: Mutex<Option<&str>> = Mutex::new(None);

fn pretended_chip() -> Option<&'static str> {
    #[cfg(feature = "test-hooks")]
    return *PRETENDED.lock().unwrap();
    #[cfg(not(feature = "test-hooks"))]
    None
}

/// The system's decoder's socket, where there is one.
fn decoder_socket() -> Option<PathBuf> {
    #[cfg(feature = "test-hooks")]
    if let Some(path) = DECODER_SOCKET.lock().unwrap().clone() {
        return path.exists().then_some(path);
    }
    let path = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("rouge-media/decode");
    path.exists().then_some(path)
}

/// What the chip's sink takes, when the chip's way is to be taken whatever the decoder gives.
fn forced_chip_caps() -> Option<&'static CStr> {
    #[cfg(feature = "test-hooks")]
    return *AS_CHIPS.lock().unwrap();
    #[cfg(not(feature = "test-hooks"))]
    None
}

/// One open file. Dropping it ends it: the sound stops and the file is closed.
pub struct Player {
    inner: Arc<Inner>,
    bus_thread: Option<JoinHandle<()>>,
}

struct Inner {
    shared: Box<Shared>,
    /// Read by GStreamer by its number, so it is open for as long as the pipeline is there.
    _file: File,
}

/// What GStreamer's callbacks are given.
struct Shared {
    gst: &'static Gst,
    pipeline: Ptr,
    bus: Ptr,
    /// The file's number, to begin it again.
    fd: i32,
    hold: Arc<dyn SurfaceHold>,
    told: Box<dyn Fn(State) + Send + Sync>,
    /// Held while the pipeline's state is changed, so that nothing starts one that has failed.
    gate: Mutex<()>,
    is_over: AtomicBool,
    is_sought: AtomicBool,
    has_picture: AtomicBool,
    has_sound: AtomicBool,
    /// The video's width and height, in the halves of one number. Zero until the first picture.
    size: AtomicU64,
    /// Where the checks take the sound instead of the speakers (`Player::open_heard`).
    heard: Option<Heard>,
    /// What was made behind the decoder's pads, to be taken out when the file is begun again.
    made: Mutex<Vec<Ptr>>,
    /// Whether the caller last asked for playing.
    is_wanted_playing: AtomicBool,
    /// While the file is begun again, the first pictures are not shown: they are not of where it was.
    is_hidden: AtomicBool,
    /// The surface has refused a dmabuf, or the chip's way failed: pictures go through memory.
    is_memory_only: AtomicBool,
    /// The dmabuf way is in use.
    is_dmabuf: AtomicBool,
    /// The decoder's name.
    decoder: Mutex<String>,
    /// The colours that the file names, in GStreamer's word for them.
    colorimetry: Mutex<Option<String>>,
    /// As the file's tag says it.
    turn: Mutex<Turn>,
    /// The system's decoder's socket, where there was one when the file was opened.
    socket: Option<PathBuf>,
    /// The elements that talk to it, one a stream. Each goes only once its element is at rest.
    /// Boxed: the pads hold their element's address.
    #[allow(clippy::vec_box)]
    system: Mutex<Vec<Box<system::Element>>>,
    /// A format that the system's decoder also takes was left to a chip's.
    is_chip_tried: AtomicBool,
    /// The chip's decoder did not do it: the system's is asked from now on.
    is_system_only: AtomicBool,
    /// Between that and the file's beginning again, what the run that ends says is not heeded.
    is_retrying: AtomicBool,
}

// SAFETY: GStreamer's objects may be called from any thread.
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

impl Player {
    /// Opens `file` and shows its first picture on `hold`, paused. `told` is called on the player's
    /// own thread at each change of state. An error says that there is no GStreamer to play with.
    ///
    /// The first call of a process loads GStreamer and may take a while.
    pub fn open(file: File, hold: Arc<dyn SurfaceHold>, told: impl Fn(State) + Send + Sync + 'static) -> Result<Player, String> {
        Player::start(file, hold, Box::new(told), None)
    }

    /// As [`Player::open`], with the sound given to `heard` and not to the speakers.
    #[cfg(feature = "test-hooks")]
    pub fn open_heard(file: File, hold: Arc<dyn SurfaceHold>, told: impl Fn(State) + Send + Sync + 'static, heard: Heard) -> Result<Player, String> {
        Player::start(file, hold, Box::new(told), Some(heard))
    }

    fn start(
        mut file: File,
        hold: Arc<dyn SurfaceHold>,
        told: Box<dyn Fn(State) + Send + Sync>,
        heard: Option<Heard>,
    ) -> Result<Player, String> {
        let gst = gst::get()?;
        // A pipe cannot be rewound, and is then told as what GStreamer makes of it.
        let _ = file.seek(SeekFrom::Start(0));
        // SAFETY: a new pipeline and its bus, unreferenced by `Shared::drop`.
        let (pipeline, bus) = unsafe {
            let pipeline = (gst.gst_pipeline_new)(std::ptr::null());
            (pipeline, (gst.gst_element_get_bus)(pipeline))
        };
        let shared = Box::new(Shared {
            gst,
            pipeline,
            bus,
            fd: file.as_raw_fd(),
            made: Mutex::default(),
            is_wanted_playing: AtomicBool::new(false),
            is_hidden: AtomicBool::new(false),
            is_memory_only: AtomicBool::new(false),
            is_dmabuf: AtomicBool::new(false),
            decoder: Mutex::default(),
            colorimetry: Mutex::default(),
            turn: Mutex::default(),
            socket: decoder_socket(),
            system: Mutex::default(),
            is_chip_tried: AtomicBool::new(false),
            is_system_only: AtomicBool::new(false),
            is_retrying: AtomicBool::new(false),
            hold,
            told,
            gate: Mutex::new(()),
            is_over: AtomicBool::new(false),
            is_sought: AtomicBool::new(false),
            has_picture: AtomicBool::new(false),
            has_sound: AtomicBool::new(false),
            size: AtomicU64::new(0),
            heard,
        });
        // Stopping the pipeline must not drop what is on its way to the player's thread.
        shared.set(pipeline, c"auto-flush-bus", "false");
        let source = shared.add("fdsrc")?;
        shared.set(source, c"fd", &file.as_raw_fd().to_string());
        let decode = shared.add("decodebin")?;
        // These two stay when the file is begun again.
        shared.made.lock().unwrap().clear();
        // SAFETY: two elements of this pipeline, and callbacks whose data outlives it (`Shared::drop`).
        unsafe {
            if (gst.gst_element_link)(source, decode) == 0 {
                return Err("GStreamer could not be set up".to_string());
            }
            let data = (&raw const *shared).cast_mut().cast::<c_void>();
            let on = |signal: &CStr, callback: *const c_void| {
                (gst.g_signal_connect_data)(decode, signal.as_ptr(), callback, data, std::ptr::null_mut(), 0);
            };
            on(c"autoplug-select", autoplug_select as *const c_void);
            on(c"autoplug-continue", autoplug_continue as *const c_void);
            on(c"unknown-type", unknown_type as *const c_void);
            on(c"pad-added", pad_added as *const c_void);
            on(c"no-more-pads", no_more_pads as *const c_void);
            (gst.gst_element_set_state)(pipeline, gst::STATE_PAUSED);
        }
        // Posted to the player's thread.
        let bus = BusRef::new(gst, bus);
        shared.hold.when_refused(Box::new(move || bus.post(c"refused")));
        let inner = Arc::new(Inner { shared, _file: file });
        let theirs = inner.clone();
        let bus_thread = std::thread::Builder::new().name("kit-video".to_string()).spawn(move || theirs.shared.listen());
        Ok(Player { inner, bus_thread: Some(bus_thread.map_err(|e| e.to_string())?) })
    }

    pub fn play(&self) {
        self.inner.shared.is_wanted_playing.store(true, Ordering::SeqCst);
        self.inner.shared.change(gst::STATE_PLAYING);
    }

    pub fn pause(&self) {
        self.inner.shared.is_wanted_playing.store(false, Ordering::SeqCst);
        self.inner.shared.change(gst::STATE_PAUSED);
    }

    /// Goes to the picture at `seconds`. Playing goes on from there; paused, that picture is shown.
    pub fn seek(&self, seconds: f64) {
        let shared = &*self.inner.shared;
        let _gate = shared.gate.lock().unwrap();
        if shared.is_over.load(Ordering::SeqCst) {
            return;
        }
        shared.is_sought.store(true, Ordering::SeqCst);
        shared.go_to(seconds);
    }

    /// Where playing is, in seconds, once ready.
    pub fn position(&self) -> Option<f64> {
        self.inner.shared.query(self.inner.shared.gst.gst_element_query_position)
    }

    /// How long the file is, in seconds, once ready and if it says.
    pub fn duration(&self) -> Option<f64> {
        self.inner.shared.query(self.inner.shared.gst.gst_element_query_duration)
    }

    /// The width and height that the picture is seen at, turned and with its pixels' shape, once one
    /// was shown.
    pub fn size(&self) -> Option<(u32, u32)> {
        let size = self.inner.shared.size.load(Ordering::SeqCst);
        (size != 0).then_some(((size >> 32) as u32, size as u32))
    }

    /// How the file is being decoded.
    pub fn way(&self) -> Way {
        let shared = &*self.inner.shared;
        Way { decoder: shared.decoder.lock().unwrap().clone(), is_dmabuf: shared.is_dmabuf.load(Ordering::SeqCst) }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let shared = &*self.inner.shared;
        shared.end();
        shared.post(c"quit");
        if let Some(thread) = self.bus_thread.take() {
            // A player dropped by its own `told` is on that thread, which ends by itself.
            if thread.thread().id() != std::thread::current().id() {
                let _ = thread.join();
            }
        }
    }
}

impl Shared {
    fn add(&self, factory: &str) -> Result<Ptr, String> {
        let name = CString::new(factory).expect("a name");
        // SAFETY: a new element, which the pipeline owns once added.
        let element = unsafe { (self.gst.gst_element_factory_make)(name.as_ptr(), std::ptr::null()) };
        if element.is_null() {
            return Err(format!("GStreamer has no {factory}"));
        }
        // SAFETY: as above.
        unsafe { (self.gst.gst_bin_add)(self.pipeline, element) };
        self.made.lock().unwrap().push(element);
        Ok(element)
    }

    fn set(&self, element: Ptr, property: &CStr, value: &str) {
        let value = CString::new(value).expect("a value");
        // SAFETY: a property that the element has, given as text.
        unsafe { (self.gst.gst_util_set_object_arg)(element, property.as_ptr(), value.as_ptr()) };
    }

    /// The pipeline goes to `seconds`. Under the gate.
    fn go_to(&self, seconds: f64) {
        // Every seek flushes: without it old pictures come first, and a paused one never returns.
        let flags = gst::SEEK_FLUSH | gst::SEEK_ACCURATE;
        let at = (seconds.max(0.0) * 1e9) as i64;
        // SAFETY: this player's pipeline.
        unsafe { (self.gst.gst_element_seek_simple)(self.pipeline, gst::FORMAT_TIME, flags, at) };
    }

    /// Begins the file again where it was, on the player's own thread: the sound output is tried anew, and
    /// the way of the pictures chosen anew.
    fn begin_again(&self) {
        let at = self.query(self.gst.gst_element_query_position);
        let _gate = self.gate.lock().unwrap();
        if self.is_over.load(Ordering::SeqCst) {
            return;
        }
        let gst = self.gst;
        self.is_hidden.store(true, Ordering::SeqCst);
        // SAFETY: this player's pipeline and bus; the streaming threads have ended once it is at rest,
        // and only then are its elements taken out.
        unsafe {
            self.stop_system();
            (gst.gst_element_set_state)(self.pipeline, gst::STATE_NULL);
            loop {
                // What the run that ended had still to say of its failing.
                let message = (gst.gst_bus_pop_filtered)(self.bus, gst::MESSAGE_ERROR);
                if message.is_null() {
                    break;
                }
                (gst.gst_mini_object_unref)(message.cast());
            }
            let made = self.made.lock().unwrap().clone();
            self.take_out(&made);
            self.system.lock().unwrap().clear();
            self.is_chip_tried.store(false, Ordering::SeqCst);
            self.is_retrying.store(false, Ordering::SeqCst);
            self.has_picture.store(false, Ordering::SeqCst);
            self.has_sound.store(false, Ordering::SeqCst);
            self.is_dmabuf.store(false, Ordering::SeqCst);
            libc::lseek(self.fd, 0, libc::SEEK_SET);
            (gst.gst_element_set_state)(self.pipeline, gst::STATE_PAUSED);
            (gst.gst_element_get_state)(self.pipeline, std::ptr::null_mut(), std::ptr::null_mut(), 10_000_000_000);
        }
        self.is_hidden.store(false, Ordering::SeqCst);
        self.go_to(at.unwrap_or(0.0));
        if self.is_wanted_playing.load(Ordering::SeqCst) {
            // SAFETY: as above.
            unsafe { (gst.gst_element_set_state)(self.pipeline, gst::STATE_PLAYING) };
        }
    }

    fn change(&self, state: i32) {
        let _gate = self.gate.lock().unwrap();
        if !self.is_over.load(Ordering::SeqCst) {
            // SAFETY: this player's pipeline.
            unsafe { (self.gst.gst_element_set_state)(self.pipeline, state) };
        }
    }

    /// Stops the pipeline for good.
    fn end(&self) {
        let _gate = self.gate.lock().unwrap();
        self.is_over.store(true, Ordering::SeqCst);
        self.stop_system();
        // SAFETY: this player's pipeline.
        unsafe { (self.gst.gst_element_set_state)(self.pipeline, gst::STATE_NULL) };
    }

    /// Ends every wait for the system's decoder, so that the pipeline can be stopped.
    fn stop_system(&self) {
        self.system.lock().unwrap().iter().for_each(|element| element.stop());
    }

    /// Whether this format, which a chip's decoder did not do, can go to the system's instead. Then the
    /// file is begun again.
    fn leave_the_chip(&self) -> bool {
        if self.socket.is_none() || !self.is_chip_tried.load(Ordering::SeqCst) || self.is_system_only.load(Ordering::SeqCst) {
            return false;
        }
        if !self.is_retrying.swap(true, Ordering::SeqCst) {
            self.post(c"system");
        }
        true
    }

    fn query(&self, ask: unsafe extern "C" fn(Ptr, i32, *mut i64) -> i32) -> Option<f64> {
        let mut nanoseconds = -1;
        // SAFETY: one of the pipeline's two queries by time.
        let is_known = unsafe { ask(self.pipeline, gst::FORMAT_TIME, &mut nanoseconds) } != 0;
        (is_known && nanoseconds >= 0).then_some(nanoseconds as f64 / 1e9)
    }

    fn post(&self, what: &CStr) {
        post(self.gst, self.bus, what);
    }

    /// From a streaming thread: nothing more is shown or started, and the player's thread says why.
    fn refuse(&self) {
        self.is_over.store(true, Ordering::SeqCst);
        self.post(c"unsupported");
    }

    fn tell(&self, state: &mut State, now: State) {
        if *state != now && !matches!(state, State::Unsupported | State::Unreadable | State::Busy) {
            *state = now;
            (self.told)(now);
        }
    }

    /// The player's thread: what the pipeline says, until the player is dropped.
    fn listen(&self) {
        let mut state = State::Opening;
        // Once for a failure after the file was playing: a sound server that goes away ends the pipeline,
        // and a new one is silent.
        let mut has_tried_again = false;
        let gst = self.gst;
        loop {
            // SAFETY: waits for a message, which is unreferenced below.
            let message = unsafe { (gst.gst_bus_timed_pop)(self.bus, u64::MAX) };
            if message.is_null() {
                continue;
            }
            // SAFETY: a message that we hold.
            let (kind, from) = unsafe { ((*message).type_, (*message).src) };
            let mut is_done = false;
            match kind {
                gst::MESSAGE_APPLICATION => {
                    // SAFETY: the structure and its name live as long as the message.
                    let name = unsafe { CStr::from_ptr((gst.gst_structure_get_name)((gst.gst_message_get_structure)(message))) };
                    match name.to_bytes() {
                        b"unsupported" => {
                            self.end();
                            self.tell(&mut state, State::Unsupported);
                        }
                        b"busy" => {
                            self.end();
                            self.tell(&mut state, State::Busy);
                        }
                        b"system" => {
                            eprintln!("kit: video: the video chip does not decode this, the system's decoder is asked");
                            self.is_system_only.store(true, Ordering::SeqCst);
                            self.begin_again();
                        }
                        b"refused" => {
                            // Said for each picture refused; the first is heeded.
                            if !self.is_memory_only.swap(true, Ordering::SeqCst) && self.is_dmabuf.load(Ordering::SeqCst) {
                                eprintln!("kit: video: a dmabuf was refused, the pictures go through memory");
                                self.begin_again();
                            }
                        }
                        _ => is_done = true,
                    }
                }
                gst::MESSAGE_ERROR => {
                    let mut error: *mut gst::Error = std::ptr::null_mut();
                    // SAFETY: an error message; the error is ours to free.
                    let is_of_kind = unsafe {
                        (gst.gst_message_parse_error)(message, &mut error, std::ptr::null_mut());
                        let is = (*error).domain == (gst.gst_stream_error_quark)() && gst::STREAM_ERRORS_OF_KIND.contains(&(*error).code);
                        (gst.g_error_free)(error);
                        is
                    };
                    // One that follows a refusal is that refusal's.
                    let was_refused = self.is_over.load(Ordering::SeqCst);
                    // The chip's way may fail where memory would not, at any time.
                    let is_chips = self.is_dmabuf.load(Ordering::SeqCst) && !self.is_memory_only.load(Ordering::SeqCst);
                    let is_later = matches!(state, State::Ready | State::Ended) && !has_tried_again;
                    if !was_refused && !is_chips && (self.is_retrying.load(Ordering::SeqCst) || self.leave_the_chip()) {
                        // The message that was posted begins the file again.
                    } else if !was_refused && (is_chips || is_later) {
                        if is_chips {
                            self.is_memory_only.store(true, Ordering::SeqCst);
                            eprintln!("kit: video: the video chip's way failed, the pictures go through memory");
                        } else {
                            has_tried_again = true;
                        }
                        self.begin_again();
                    } else {
                        self.end();
                        self.tell(&mut state, if is_of_kind || was_refused { State::Unsupported } else { State::Unreadable });
                    }
                }
                gst::MESSAGE_EOS => {
                    self.change(gst::STATE_PAUSED);
                    self.is_sought.store(false, Ordering::SeqCst);
                    self.tell(&mut state, State::Ended);
                }
                gst::MESSAGE_ASYNC_DONE if from == self.pipeline && !self.is_over.load(Ordering::SeqCst) => {
                    // The first picture is there, or the one after a seek from the end.
                    let is_sought_back = state == State::Ended && self.is_sought.load(Ordering::SeqCst);
                    let has_opened = state == State::Opening && (self.has_picture.load(Ordering::SeqCst) || self.has_sound.load(Ordering::SeqCst));
                    if has_opened || is_sought_back {
                        self.tell(&mut state, State::Ready);
                    }
                }
                _ => {}
            }
            // SAFETY: ours.
            unsafe { (gst.gst_mini_object_unref)(message.cast()) };
            if is_done {
                return;
            }
        }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        // SAFETY: stopped first, so that no callback runs any more; each unreferenced once.
        unsafe {
            (self.gst.gst_element_set_state)(self.pipeline, gst::STATE_NULL);
            (self.gst.gst_object_unref)(self.pipeline);
            (self.gst.gst_object_unref)(self.bus);
        }
    }
}

/// Which element may be tried for a stream: one of the list, and no other.
unsafe extern "C" fn autoplug_select(_bin: Ptr, _pad: Ptr, caps: Ptr, factory: Ptr, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`; the name is ours to free.
    unsafe {
        let shared = &*data.cast::<Shared>();
        let gst = shared.gst;
        // What the file names, as its stream says it on the way to a decoder. A decoder's own word, further
        // on, is filled in by GStreamer's rule where the file names nothing.
        let kind = gst.kind(caps);
        if kind.starts_with("video/x-")
            && kind != "video/x-raw"
            && let Some(named) = gst.string((gst.gst_caps_get_structure)(caps, 0), c"colorimetry")
        {
            *shared.colorimetry.lock().unwrap() = Some(named);
        }
        let name = (gst.gst_object_get_name)(factory);
        let is_allowed = CStr::from_ptr(name).to_str().is_ok_and(|name| decoders::ALLOWED.contains(&name) || pretended_chip() == Some(name));
        (gst.g_free)(name.cast());
        if is_allowed { gst::AUTOPLUG_TRY } else { gst::AUTOPLUG_SKIP }
    }
}

/// Whether decodebin goes on with a pad of these caps. It stops at a demuxer's parsed stream that the
/// system's decoder is to take, and that pad is given out as it is.
unsafe extern "C" fn autoplug_continue(_bin: Ptr, _pad: Ptr, caps: Ptr, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    let Some(codec) = shared.system_codec(caps) else { return 1 };
    if shared.socket.is_none() {
        return 1;
    }
    let chip = decoders::CHIPS.iter().find(|chip| chip.0 == codec);
    if let Some((_, names)) = chip
        && !shared.is_system_only.load(Ordering::SeqCst)
        && names.iter().copied().chain(pretended_chip()).any(|name| shared.has_factory(name))
    {
        shared.is_chip_tried.store(true, Ordering::SeqCst);
        return 1;
    }
    0
}

/// A stream that nothing on the list takes. A file with such a picture or sound is not played in part.
unsafe extern "C" fn unknown_type(_bin: Ptr, _pad: Ptr, caps: Ptr, data: Ptr) {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    let kind = shared.gst.kind(caps);
    if shared.system_codec(caps).is_some_and(|codec| codec != "aac") && shared.leave_the_chip() {
        return;
    }
    if ["video/", "audio/", "image/"].iter().any(|prefix| kind.starts_with(prefix)) {
        shared.refuse();
    }
}

unsafe extern "C" fn no_more_pads(_bin: Ptr, data: Ptr) {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    if !shared.has_picture.load(Ordering::SeqCst) && !shared.has_sound.load(Ordering::SeqCst) && !shared.is_retrying.load(Ordering::SeqCst) {
        shared.refuse();
    }
}

/// A decoded stream: the first of pictures and the first of sound get their way out.
unsafe extern "C" fn pad_added(_bin: Ptr, pad: Ptr, data: Ptr) {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    let gst = shared.gst;
    // SAFETY: a pad of the decoder's; the caps are ours to unreference.
    let kind = unsafe {
        let mut caps = (gst.gst_pad_get_current_caps)(pad);
        if caps.is_null() {
            caps = (gst.gst_pad_query_caps)(pad, std::ptr::null_mut());
        }
        let kind = gst.kind(caps);
        if !caps.is_null() {
            (gst.gst_mini_object_unref)(caps);
        }
        kind
    };
    let made = match kind.as_str() {
        "video/x-raw" if !shared.has_picture.swap(true, Ordering::SeqCst) => {
            *shared.decoder.lock().unwrap() = shared.maker(pad);
            shared.picture_way(pad)
        }
        "audio/x-raw" if !shared.has_sound.swap(true, Ordering::SeqCst) => shared.sound_way(pad),
        "video/x-h264" | "video/x-h265" if !shared.has_picture.swap(true, Ordering::SeqCst) => {
            *shared.decoder.lock().unwrap() = "system".to_string();
            shared.system_way(pad, true)
        }
        "audio/mpeg" if !shared.has_sound.swap(true, Ordering::SeqCst) => shared.system_way(pad, false),
        _ => Ok(()),
    };
    if made.is_err() {
        shared.refuse();
    }
}

impl Shared {
    /// The name of the element whose pad the decoder's bin shows here.
    fn maker(&self, pad: Ptr) -> String {
        let gst = self.gst;
        // SAFETY: a pad of the pipeline's; each object that is asked for is ours to unreference.
        unsafe {
            let inner = (gst.gst_ghost_pad_get_target)(pad);
            if inner.is_null() {
                return String::new();
            }
            let element = (gst.gst_pad_get_parent_element)(inner);
            (gst.gst_object_unref)(inner);
            if element.is_null() {
                return String::new();
            }
            let name = (gst.gst_object_get_name)((gst.gst_element_get_factory)(element));
            let text = CStr::from_ptr(name).to_string_lossy().into_owned();
            (gst.g_free)(name.cast());
            (gst.gst_object_unref)(element);
            text
        }
    }

    /// The system's decoder's name for a demuxer's parsed stream of these caps, if it takes such.
    fn system_codec(&self, caps: Ptr) -> Option<&'static str> {
        let gst = self.gst;
        let kind = gst.kind(caps);
        if !matches!(kind.as_str(), "video/x-h264" | "video/x-h265" | "audio/mpeg") {
            return None;
        }
        // SAFETY: the caps that the caller holds, and their structure.
        unsafe {
            let structure = (gst.gst_caps_get_structure)(caps, 0);
            if kind == "audio/mpeg" {
                let (mut version, mut is_framed) = (0, 0);
                (gst.gst_structure_get_int)(structure, c"mpegversion".as_ptr(), &mut version);
                (gst.gst_structure_get_boolean)(structure, c"framed".as_ptr(), &mut is_framed);
                return (matches!(version, 2 | 4) && is_framed != 0).then_some("aac");
            }
            if gst.string(structure, c"alignment").as_deref() != Some("au") {
                return None;
            }
        }
        Some(if kind == "video/x-h264" { "h264" } else { "hevc" })
    }

    fn has_factory(&self, name: &str) -> bool {
        let Ok(name) = CString::new(name) else { return false };
        // SAFETY: a factory that is found is ours to unreference.
        unsafe {
            let factory = (self.gst.gst_element_factory_find)(name.as_ptr());
            if factory.is_null() {
                return false;
            }
            (self.gst.gst_object_unref)(factory);
        }
        true
    }

    /// A compressed stream's way: our element, which the system's decoder is behind, and then as decoded
    /// pictures or sound go.
    fn system_way(&self, pad: Ptr, is_picture: bool) -> Result<(), String> {
        let gst = self.gst;
        let path = self.socket.clone().ok_or("no decoder")?;
        let (bin, element) = system::make(gst, self.bus, path)?;
        {
            let mut system = self.system.lock().unwrap();
            if self.is_over.load(Ordering::SeqCst) {
                element.stop();
            }
            system.push(element);
        }
        // SAFETY: a new element, which the pipeline owns once added, and its two pads.
        unsafe {
            (gst.gst_bin_add)(self.pipeline, bin);
            self.made.lock().unwrap().push(bin);
            let out = (gst.gst_element_get_static_pad)(bin, c"src".as_ptr());
            let made = if is_picture { self.picture_way(out) } else { self.sound_way(out) };
            (gst.gst_object_unref)(out);
            made?;
        }
        self.join(pad, &[bin])
    }

    /// Whether whoever is behind the pad can give its pictures as dmabufs.
    fn gives_dmabufs(&self, pad: Ptr) -> bool {
        let gst = self.gst;
        // SAFETY: a pad of the pipeline's; the caps and their text are ours to free.
        unsafe {
            let caps = (gst.gst_pad_query_caps)(pad, std::ptr::null_mut());
            if caps.is_null() {
                return false;
            }
            let text = (gst.gst_caps_to_string)(caps);
            let has = CStr::from_ptr(text).to_string_lossy().contains("memory:DMABuf");
            (gst.g_free)(text.cast());
            (gst.gst_mini_object_unref)(caps);
            has
        }
    }

    fn picture_way(&self, pad: Ptr) -> Result<(), String> {
        let forced = forced_chip_caps();
        if !self.is_memory_only.load(Ordering::SeqCst) && (forced.is_some() || self.gives_dmabufs(pad)) && chip::get().is_some() {
            let queue = self.picture_queue()?;
            // A buffer that waits here is one that the decoder cannot use.
            for (limit, value) in [(c"max-size-buffers", "3"), (c"max-size-bytes", "0"), (c"max-size-time", "0")] {
                self.set(queue, limit, value);
            }
            let sink = self.add("appsink")?;
            self.set(sink, c"sync", "true");
            self.set(sink, c"enable-last-sample", "false");
            self.set(sink, c"caps", &forced.unwrap_or(chip::CAPS).to_string_lossy());
            self.listen_to(sink, gst::SinkCallbacks {
                eos: None,
                new_preroll: Some(preroll_picture),
                new_sample: Some(new_picture),
                new_event: 0,
                propose_allocation: Some(propose),
                spare: [0; 6],
            });
            self.is_dmabuf.store(true, Ordering::SeqCst);
            if self.join(pad, &[queue, sink]).is_ok() {
                return Ok(());
            }
            // The decoder cannot give such pictures for this stream after all: the way through memory.
            self.is_dmabuf.store(false, Ordering::SeqCst);
            self.take_out(&[queue, sink]);
        }
        let queue = self.picture_queue()?;
        let convert = self.add("videoconvert")?;
        let format = self.add("capsfilter")?;
        // The planes as the renderer takes them: it makes the colours, and nothing here does.
        self.set(format, c"caps", "video/x-raw,format=NV12");
        let sink = self.add("appsink")?;
        self.set(sink, c"sync", "true");
        self.listen_to(sink, gst::SinkCallbacks {
            eos: None,
            new_preroll: Some(preroll_picture),
            new_sample: Some(new_picture),
            new_event: 0,
            propose_allocation: None,
            spare: [0; 6],
        });
        self.join(pad, &[queue, convert, format, sink])
    }

    /// The first element of the pictures' way. The tags that pass it tell how the picture is turned, ahead of
    /// the pictures that they are for.
    fn picture_queue(&self) -> Result<Ptr, String> {
        let queue = self.add("queue")?;
        let data = (&raw const *self).cast_mut().cast::<c_void>();
        // SAFETY: the pad of an element of this pipeline, whose data outlives it.
        unsafe {
            let first = (self.gst.gst_element_get_static_pad)(queue, c"sink".as_ptr());
            (self.gst.gst_pad_add_probe)(first, gst::PAD_PROBE_EVENT_DOWNSTREAM, passing, data, std::ptr::null_mut());
            (self.gst.gst_object_unref)(first);
        }
        Ok(queue)
    }

    /// Takes these of the elements that were made out of the pipeline, stopped.
    fn take_out(&self, elements: &[Ptr]) {
        self.made.lock().unwrap().retain(|made| !elements.contains(made));
        for &element in elements {
            // SAFETY: an element of this pipeline, which lets it go.
            unsafe {
                (self.gst.gst_element_set_state)(element, gst::STATE_NULL);
                (self.gst.gst_bin_remove)(self.pipeline, element);
            }
        }
    }

    fn sound_way(&self, pad: Ptr) -> Result<(), String> {
        let mut way = vec![self.add("queue")?, self.add("audioconvert")?, self.add("audioresample")?];
        if self.heard.is_some() {
            let format = self.add("capsfilter")?;
            self.set(format, c"caps", "audio/x-raw,format=F32LE,channels=1");
            let sink = self.add("appsink")?;
            self.set(sink, c"sync", "true");
            self.listen_to(sink, gst::SinkCallbacks {
                eos: None,
                new_preroll: None,
                new_sample: Some(new_sound),
                new_event: 0,
                propose_allocation: None,
                spare: [0; 6],
            });
            way.extend([format, sink]);
            return self.join(pad, &way);
        }
        way.push(self.speakers()?);
        self.join(pad, &way)
    }

    /// The sound output, tried before it is used. Where no sound server is reached (none runs, or the app
    /// may not play sound), the sound is thrown away at the pace of the system's clock, which then paces
    /// the pictures.
    fn speakers(&self) -> Result<Ptr, String> {
        let gst = self.gst;
        // SAFETY: a new element of nobody's yet, given to the pipeline or let go.
        unsafe {
            let output = (gst.gst_element_factory_make)(c"pulsesink".as_ptr(), std::ptr::null());
            if !output.is_null() {
                // It connects to the server on the way to READY.
                if (gst.gst_element_set_state)(output, gst::STATE_READY) != 0 {
                    (gst.gst_bin_add)(self.pipeline, output);
                    self.made.lock().unwrap().push(output);
                    return Ok(output);
                }
                (gst.gst_element_set_state)(output, gst::STATE_NULL);
                (gst.gst_object_unref)(output);
            }
        }
        let silent = self.add("fakesink")?;
        self.set(silent, c"sync", "true");
        Ok(silent)
    }

    fn listen_to(&self, sink: Ptr, callbacks: gst::SinkCallbacks) {
        let data = (&raw const *self).cast_mut().cast::<c_void>();
        // SAFETY: an appsink; the callbacks are copied, and their data outlives the pipeline.
        unsafe { (self.gst.gst_app_sink_set_callbacks)(sink, &callbacks, data, None) };
    }

    /// Links the elements one to the next and the decoder's pad to the first, and starts them.
    fn join(&self, pad: Ptr, way: &[Ptr]) -> Result<(), String> {
        let gst = self.gst;
        // SAFETY: elements of this pipeline, and a pad of its decoder.
        unsafe {
            for pair in way.windows(2) {
                if (gst.gst_element_link)(pair[0], pair[1]) == 0 {
                    return Err("a link failed".to_string());
                }
            }
            for &element in way.iter().rev() {
                (gst.gst_element_sync_state_with_parent)(element);
            }
            let first = (gst.gst_element_get_static_pad)(way[0], c"sink".as_ptr());
            let linked = (gst.gst_pad_link)(pad, first);
            (gst.gst_object_unref)(first);
            if linked != 0 {
                return Err("a link failed".to_string());
            }
        }
        Ok(())
    }

    /// Lends the bytes of a sample to `read`, with its caps' first structure; unreferences it.
    fn read(&self, sample: Ptr, read: impl FnOnce(Ptr, &[u8])) {
        if sample.is_null() {
            return;
        }
        let gst = self.gst;
        // SAFETY: a sample that was handed to us, mapped for reading while `read` runs.
        unsafe {
            let buffer = (gst.gst_sample_get_buffer)(sample);
            let structure = (gst.gst_caps_get_structure)((gst.gst_sample_get_caps)(sample), 0);
            let mut map = gst::MapInfo::empty();
            if (gst.gst_buffer_map)(buffer, &mut map, gst::MAP_READ) != 0 {
                read(structure, std::slice::from_raw_parts(map.data, map.size));
                (gst.gst_buffer_unmap)(buffer, &mut map);
            }
            (gst.gst_mini_object_unref)(sample);
        }
    }

    fn number(&self, structure: Ptr, name: &CStr) -> u32 {
        let mut value = 0;
        // SAFETY: a structure that the caller holds.
        unsafe { (self.gst.gst_structure_get_int)(structure, name.as_ptr(), &mut value) };
        value.max(0) as u32
    }

    /// The form of a sample's picture of `height` lines.
    fn form(&self, structure: Ptr, height: u32) -> Form {
        let (mut wide, mut high) = (1, 1);
        // SAFETY: a structure that the caller holds. One without the field leaves both as they are.
        unsafe { (self.gst.gst_structure_get_fraction)(structure, c"pixel-aspect-ratio".as_ptr(), &mut wide, &mut high) };
        let pixel = match (u32::try_from(wide), u32::try_from(high)) {
            (Ok(wide @ 1..), Ok(high @ 1..)) => PixelShape { wide, high },
            _ => PixelShape::default(),
        };
        // A picture of the system's decoder says its own colours, in its caps.
        let named = self.gst.string(structure, c"kit-color").or_else(|| self.colorimetry.lock().unwrap().clone());
        let color = form::color(named.as_deref(), height);
        Form { turn: *self.turn.lock().unwrap(), pixel, color }
    }

    fn keep_size(&self, (width, height): (u32, u32)) {
        self.size.store(u64::from(width) << 32 | u64::from(height), Ordering::SeqCst);
    }

    fn show(&self, sample: Ptr) {
        let is_shown = !self.is_over.load(Ordering::SeqCst) && !self.is_hidden.load(Ordering::SeqCst);
        if self.is_dmabuf.load(Ordering::SeqCst) {
            let Some(chip) = chip::get() else { return };
            if sample.is_null() {
                return;
            }
            if !is_shown {
                // SAFETY: ours.
                unsafe { (self.gst.gst_mini_object_unref)(sample) };
                return;
            }
            // SAFETY: the sample is handed over; its caps are read while it is held.
            let seen = unsafe {
                let structure = (self.gst.gst_caps_get_structure)((self.gst.gst_sample_get_caps)(sample), 0);
                chip::show(self.gst, chip, sample, &*self.hold, |height| self.form(structure, height))
            };
            match seen {
                Some(seen) => self.keep_size(seen),
                None => self.post(c"refused"),
            }
            return;
        }
        self.read(sample, |structure, data| {
            let (width, height) = (self.number(structure, c"width") as usize, self.number(structure, c"height") as usize);
            // GStreamer's own layout of NV12: rows of a multiple of four bytes, an even number of luma rows.
            let (stride, rows) = (width.next_multiple_of(4), height.next_multiple_of(2));
            // The renderer takes even sizes only: an odd last row or column is left out.
            let (width, height) = (width & !1, height & !1);
            if width == 0 || height == 0 || !is_shown || data.len() < stride * rows * 3 / 2 {
                return;
            }
            let form = self.form(structure, height as u32);
            self.keep_size(form.seen(width as u32, height as u32));
            let (luma, chroma) = data.split_at(stride * rows);
            let handle = FrameHandle::Nv12 { luma, luma_stride: stride as u32, chroma, chroma_stride: stride as u32 };
            self.hold.present(Layer::Main, Frame { handle, width: width as u32, height: height as u32, alpha: Alpha::Opaque, form }, None);
        });
    }
}

/// The bus, for a caller that may outlive the player: it holds a reference of its own.
struct BusRef {
    gst: &'static Gst,
    bus: Ptr,
}

// SAFETY: a bus may be posted to and given back from any thread.
unsafe impl Send for BusRef {}
unsafe impl Sync for BusRef {}

impl BusRef {
    fn new(gst: &'static Gst, bus: Ptr) -> BusRef {
        // SAFETY: a live bus.
        unsafe { (gst.gst_object_ref)(bus) };
        BusRef { gst, bus }
    }

    fn post(&self, what: &CStr) {
        post(self.gst, self.bus, what);
    }
}

impl Drop for BusRef {
    fn drop(&mut self) {
        // SAFETY: the reference of `new`.
        unsafe { (self.gst.gst_object_unref)(self.bus) };
    }
}

fn post(gst: &Gst, bus: Ptr, what: &CStr) {
    // SAFETY: the structure goes to the message, and the message to the bus.
    unsafe {
        let message = (gst.gst_message_new_application)(std::ptr::null_mut(), (gst.gst_structure_new_empty)(what.as_ptr()));
        (gst.gst_bus_post)(bus, message);
    }
}

/// An event on its way into the pictures' queue.
unsafe extern "C" fn passing(_pad: Ptr, info: *mut gst::ProbeInfo, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`; the probe's data is an event, which GStreamer holds.
    unsafe {
        let shared = &*data.cast::<Shared>();
        let gst = shared.gst;
        let event = (*info).data.cast::<gst::Event>();
        if CStr::from_ptr((gst.gst_event_type_get_name)((*event).type_)).to_bytes() == b"tag" {
            let mut tags = std::ptr::null_mut();
            (gst.gst_event_parse_tag)(event, &mut tags);
            let mut value = std::ptr::null_mut();
            if (gst.gst_tag_list_get_string)(tags, c"image-orientation".as_ptr(), &mut value) != 0 {
                if let Some(turn) = form::turn(&CStr::from_ptr(value).to_string_lossy()) {
                    *shared.turn.lock().unwrap() = turn;
                }
                (gst.g_free)(value.cast());
            }
        }
    }
    gst::PAD_PROBE_OK
}

unsafe extern "C" fn propose(_sink: Ptr, query: Ptr, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`; the query is the sink's.
    unsafe {
        let shared = &*data.cast::<Shared>();
        if let Some(chip) = chip::get() {
            chip::propose(shared.gst, chip, query);
        }
    }
    1
}

/// The picture a paused pipeline waits with: after opening, and after a seek while paused.
unsafe extern "C" fn preroll_picture(sink: Ptr, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    // SAFETY: the sink that calls.
    shared.show(unsafe { (shared.gst.gst_app_sink_pull_preroll)(sink) });
    0
}

unsafe extern "C" fn new_picture(sink: Ptr, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    // SAFETY: the sink that calls.
    shared.show(unsafe { (shared.gst.gst_app_sink_pull_sample)(sink) });
    0
}

unsafe extern "C" fn new_sound(sink: Ptr, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    // SAFETY: the sink that calls.
    let sample = unsafe { (shared.gst.gst_app_sink_pull_sample)(sink) };
    shared.read(sample, |structure, data| {
        let samples: Vec<f32> = data.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
        if let Some(heard) = &shared.heard {
            heard(&samples, shared.number(structure, c"rate"));
        }
    });
    0
}
