//! Plays a video file into a surface, with the system's GStreamer (docs/proposals/video-playback.md).
//!
//! Nothing of GStreamer is loaded until the first [`Player::open`]. GStreamer keeps sound and picture
//! together by the clock of the sound output. Pictures go to the surface from its own threads, in
//! memory, as BGRA. What may decode them is [`decoders::ALLOWED`].
//!
//! Linux only: elsewhere this crate is empty.
#![cfg(target_os = "linux")]

mod decoders;
mod gst;

use std::ffi::{CStr, CString, c_void};
use std::fs::File;
use std::io::{Seek as _, SeekFrom};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use gst::{Gst, Ptr};
use kit_core::surface::{Alpha, Frame, FrameHandle, Layer, SurfaceHold};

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
    /// The file could not be read, or is broken.
    Unreadable,
}

/// The sound as it falls due, for the checks: mono samples and their rate.
pub type Heard = Box<dyn Fn(&[f32], u32) + Send + Sync>;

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
            on(c"unknown-type", unknown_type as *const c_void);
            on(c"pad-added", pad_added as *const c_void);
            on(c"no-more-pads", no_more_pads as *const c_void);
            (gst.gst_element_set_state)(pipeline, gst::STATE_PAUSED);
        }
        let inner = Arc::new(Inner { shared, _file: file });
        let theirs = inner.clone();
        let bus_thread = std::thread::Builder::new().name("kit-video".to_string()).spawn(move || theirs.shared.listen());
        Ok(Player { inner, bus_thread: Some(bus_thread.map_err(|e| e.to_string())?) })
    }

    pub fn play(&self) {
        self.inner.shared.change(gst::STATE_PLAYING);
    }

    pub fn pause(&self) {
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
        // Every seek flushes: without it old pictures come first, and a paused one never returns.
        let flags = gst::SEEK_FLUSH | gst::SEEK_ACCURATE;
        let at = (seconds.max(0.0) * 1e9) as i64;
        // SAFETY: this player's pipeline.
        unsafe { (shared.gst.gst_element_seek_simple)(shared.pipeline, gst::FORMAT_TIME, flags, at) };
    }

    /// Where playing is, in seconds, once ready.
    pub fn position(&self) -> Option<f64> {
        self.inner.shared.query(self.inner.shared.gst.gst_element_query_position)
    }

    /// How long the file is, in seconds, once ready and if it says.
    pub fn duration(&self) -> Option<f64> {
        self.inner.shared.query(self.inner.shared.gst.gst_element_query_duration)
    }

    /// The picture's width and height in pixels, once one was shown.
    pub fn size(&self) -> Option<(u32, u32)> {
        let size = self.inner.shared.size.load(Ordering::SeqCst);
        (size != 0).then_some(((size >> 32) as u32, size as u32))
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
        Ok(element)
    }

    fn set(&self, element: Ptr, property: &CStr, value: &str) {
        let value = CString::new(value).expect("a value");
        // SAFETY: a property that the element has, given as text.
        unsafe { (self.gst.gst_util_set_object_arg)(element, property.as_ptr(), value.as_ptr()) };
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
        // SAFETY: this player's pipeline.
        unsafe { (self.gst.gst_element_set_state)(self.pipeline, gst::STATE_NULL) };
    }

    fn query(&self, ask: unsafe extern "C" fn(Ptr, i32, *mut i64) -> i32) -> Option<f64> {
        let mut nanoseconds = -1;
        // SAFETY: one of the pipeline's two queries by time.
        let is_known = unsafe { ask(self.pipeline, gst::FORMAT_TIME, &mut nanoseconds) } != 0;
        (is_known && nanoseconds >= 0).then_some(nanoseconds as f64 / 1e9)
    }

    fn post(&self, what: &CStr) {
        // SAFETY: the structure goes to the message, and the message to the bus.
        unsafe {
            let message = (self.gst.gst_message_new_application)(std::ptr::null_mut(), (self.gst.gst_structure_new_empty)(what.as_ptr()));
            (self.gst.gst_bus_post)(self.bus, message);
        }
    }

    /// From a streaming thread: nothing more is shown or started, and the player's thread says why.
    fn refuse(&self) {
        self.is_over.store(true, Ordering::SeqCst);
        self.post(c"unsupported");
    }

    fn tell(&self, state: &mut State, now: State) {
        if *state != now && !matches!(state, State::Unsupported | State::Unreadable) {
            *state = now;
            (self.told)(now);
        }
    }

    /// The player's thread: what the pipeline says, until the player is dropped.
    fn listen(&self) {
        let mut state = State::Opening;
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
                    self.end();
                    self.tell(&mut state, if is_of_kind || was_refused { State::Unsupported } else { State::Unreadable });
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
unsafe extern "C" fn autoplug_select(_bin: Ptr, _pad: Ptr, _caps: Ptr, factory: Ptr, data: Ptr) -> i32 {
    // SAFETY: the data is the player's `Shared`; the name is ours to free.
    unsafe {
        let gst = (*data.cast::<Shared>()).gst;
        let name = (gst.gst_object_get_name)(factory);
        let is_allowed = CStr::from_ptr(name).to_str().is_ok_and(|name| decoders::ALLOWED.contains(&name));
        (gst.g_free)(name.cast());
        if is_allowed { gst::AUTOPLUG_TRY } else { gst::AUTOPLUG_SKIP }
    }
}

/// A stream that nothing on the list takes. A file with such a picture or sound is not played in part.
unsafe extern "C" fn unknown_type(_bin: Ptr, _pad: Ptr, caps: Ptr, data: Ptr) {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    let kind = shared.gst.kind(caps);
    if ["video/", "audio/", "image/"].iter().any(|prefix| kind.starts_with(prefix)) {
        shared.refuse();
    }
}

unsafe extern "C" fn no_more_pads(_bin: Ptr, data: Ptr) {
    // SAFETY: the data is the player's `Shared`.
    let shared = unsafe { &*data.cast::<Shared>() };
    if !shared.has_picture.load(Ordering::SeqCst) && !shared.has_sound.load(Ordering::SeqCst) {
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
        "video/x-raw" if !shared.has_picture.swap(true, Ordering::SeqCst) => shared.picture_way(pad),
        "audio/x-raw" if !shared.has_sound.swap(true, Ordering::SeqCst) => shared.sound_way(pad),
        _ => Ok(()),
    };
    if made.is_err() {
        shared.refuse();
    }
}

impl Shared {
    fn picture_way(&self, pad: Ptr) -> Result<(), String> {
        let convert = self.add("videoconvert")?;
        let format = self.add("capsfilter")?;
        self.set(format, c"caps", "video/x-raw,format=BGRA");
        let sink = self.add("appsink")?;
        self.set(sink, c"sync", "true");
        self.listen_to(sink, gst::SinkCallbacks { eos: None, new_preroll: Some(preroll_picture), new_sample: Some(new_picture), spare: [0; 8] });
        self.join(pad, &[self.add("queue")?, convert, format, sink])
    }

    fn sound_way(&self, pad: Ptr) -> Result<(), String> {
        let mut way = vec![self.add("queue")?, self.add("audioconvert")?, self.add("audioresample")?];
        if self.heard.is_some() {
            let format = self.add("capsfilter")?;
            self.set(format, c"caps", "audio/x-raw,format=F32LE,channels=1");
            let sink = self.add("appsink")?;
            self.set(sink, c"sync", "true");
            self.listen_to(sink, gst::SinkCallbacks { eos: None, new_preroll: None, new_sample: Some(new_sound), spare: [0; 8] });
            way.extend([format, sink]);
            return self.join(pad, &way);
        }
        way.push(self.add("pulsesink")?);
        self.join(pad, &way)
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

    fn show(&self, sample: Ptr) {
        self.read(sample, |structure, data| {
            let (width, height) = (self.number(structure, c"width"), self.number(structure, c"height"));
            if width == 0 || height == 0 || self.is_over.load(Ordering::SeqCst) {
                return;
            }
            let stride = data.len() / height as usize;
            if stride < width as usize * 4 {
                return;
            }
            self.size.store(u64::from(width) << 32 | u64::from(height), Ordering::SeqCst);
            let handle = FrameHandle::Bgra { data, stride: stride as u32 };
            self.hold.present(Layer::Main, Frame { handle, width, height, alpha: Alpha::Opaque }, None);
        });
    }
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
        let samples: Vec<f32> = data.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().expect("four bytes"))).collect();
        if let Some(heard) = &shared.heard {
            heard(&samples, shared.number(structure, c"rate"));
        }
    });
    0
}
