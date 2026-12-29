//! The element that decodes by the system's decoder ([`crate::service`]): a bin with two pads of our
//! own, which takes the demuxer's parsed stream and pushes pictures (NV12) and sound (`f32`) on.
//! Everything that is in the stream (a segment, a flush, the end, tags) passes through it in its
//! order, so that the clock, a seek, the preroll and the end stay GStreamer's.
//!
//! All its work is on the pad's streaming thread. A flush and [`Element::stop`] wake it from a wait for
//! the decoder.

use std::collections::VecDeque;
use std::ffi::{CStr, CString, c_void};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::gst::{self, Gst, Ptr};
use crate::picture;
use crate::service::protocol::{Format, NO_PTS};
use crate::service::{Fail, Output, Stream, Wake};
use crate::form;

/// The most that is remembered of the packets' lengths.
const LENGTHS: usize = 256;

/// What a map shows. An empty one may have no pointer at all, which a slice must not be made of.
///
/// # Safety
/// The map is of a buffer that stays mapped while the slice is used.
unsafe fn bytes(map: &gst::MapInfo) -> &[u8] {
    if map.size == 0 {
        &[]
    } else {
        // SAFETY: as above.
        unsafe { std::slice::from_raw_parts(map.data, map.size) }
    }
}

/// The decoder's time as GStreamer's. One below zero, [`NO_PTS`] among them, is none.
fn time(pts: i64) -> u64 {
    u64::try_from(pts).unwrap_or(gst::NO_TIME)
}

pub struct Element {
    gst: &'static Gst,
    /// The bus, to say why the stream ends. Its owner outlives the element.
    bus: Ptr,
    path: PathBuf,
    /// The pad that pushes on.
    out: Ptr,
    wake: Arc<Wake>,
    state: Mutex<Inside>,
}

// SAFETY: GStreamer's objects may be called from any thread, and the rest is behind locks.
unsafe impl Send for Element {}
unsafe impl Sync for Element {}

/// What the incoming caps say.
#[derive(Default, Clone, PartialEq, Eq)]
struct Input {
    codec: &'static str,
    config: Vec<u8>,
    width: u32,
    height: u32,
    framerate: Option<(i32, i32)>,
    pixel: Option<(i32, i32)>,
    colorimetry: Option<String>,
}

#[derive(Default)]
struct Inside {
    stream: Option<Stream>,
    input: Input,
    /// Held until the caps that must come before it were sent.
    segment: Option<*mut gst::Event>,
    /// A seek has flushed: the decoder is told before the next packet.
    is_flushed: bool,
    /// The caps last pushed on.
    caps: String,
    /// Each packet's time and length, to be given to what comes of it.
    lengths: VecDeque<(u64, u64)>,
    has_failed: bool,
}

/// Makes the element: the bin, its two pads and the element's state. The state must outlive the bin's
/// streaming, and go only after the bin is at rest.
pub fn make(gst: &'static Gst, bus: Ptr, path: PathBuf) -> Result<(Ptr, Box<Element>), String> {
    // SAFETY: new objects; the pads are the bin's once added, and the data outlives their functions' use.
    unsafe {
        let bin = (gst.gst_bin_new)(std::ptr::null());
        let sink = (gst.gst_pad_new)(c"sink".as_ptr(), gst::PAD_SINK);
        let src = (gst.gst_pad_new)(c"src".as_ptr(), gst::PAD_SRC);
        if bin.is_null() || sink.is_null() || src.is_null() {
            return Err("GStreamer could not be set up".to_string());
        }
        let wake = Wake::new().map_err(|e| e.to_string())?;
        let element = Box::new(Element { gst, bus, path, out: src, wake, state: Mutex::default() });
        (gst.gst_pad_set_element_private)(sink, (&raw const *element).cast_mut().cast());
        (gst.gst_pad_set_chain_function_full)(sink, chain, std::ptr::null_mut(), None);
        (gst.gst_pad_set_event_function_full)(sink, event, std::ptr::null_mut(), None);
        (gst.gst_element_add_pad)(bin, sink);
        (gst.gst_element_add_pad)(bin, src);
        Ok((bin, element))
    }
}

impl Element {
    /// Every wait of the element's ends, now and from now on: before the pipeline is stopped.
    pub fn stop(&self) {
        self.wake.stop();
    }

    /// Ends the file with a word of why.
    fn fail(&self, inside: &mut Inside, fail: Fail) -> i32 {
        if fail == Fail::Woken {
            return gst::FLOW_FLUSHING;
        }
        inside.stream = None;
        if std::mem::replace(&mut inside.has_failed, true) {
            return gst::FLOW_ERROR;
        }
        eprintln!("kit: video: the system's decoder: {fail:?}");
        let gst = self.gst;
        // The player has a state of its own for this one. Said before the flow's error, so it is heard first.
        // No room for the pictures is told the same way: it plays when it is opened anew, once there is.
        if matches!(fail, Fail::Busy | Fail::NoMemory) {
            crate::post(gst, self.bus, c"busy");
            return gst::FLOW_ERROR;
        }
        let code = match fail {
            Fail::Broken(_) => gst::STREAM_ERROR_DECODE,
            _ => gst::STREAM_ERROR_NO_DECODER,
        };
        // SAFETY: an error that the message copies; the message goes to the bus.
        unsafe {
            let error = (gst.g_error_new_literal)((gst.gst_stream_error_quark)(), code, c"the system's decoder".as_ptr());
            let message = (gst.gst_message_new_error)(std::ptr::null_mut(), error, std::ptr::null());
            (gst.g_error_free)(error);
            (gst.gst_bus_post)(self.bus, message);
        }
        gst::FLOW_ERROR
    }

    /// Reads the incoming caps.
    fn caps(&self, caps: Ptr) -> Option<Input> {
        let gst = self.gst;
        let kind = gst.kind(caps);
        let codec = match kind.as_str() {
            "video/x-h264" => "h264",
            "video/x-h265" => "hevc",
            "audio/mpeg" => "aac",
            _ => return None,
        };
        // SAFETY: the structure and what it holds live as long as the caps.
        unsafe {
            let structure = (gst.gst_caps_get_structure)(caps, 0);
            let number = |name: &CStr| {
                let mut value = 0;
                (gst.gst_structure_get_int)(structure, name.as_ptr(), &mut value);
                u32::try_from(value).unwrap_or(0)
            };
            let fraction = |name: &CStr| {
                let (mut over, mut under) = (0, 0);
                let is_there = (gst.gst_structure_get_fraction)(structure, name.as_ptr(), &mut over, &mut under) != 0;
                (is_there && over > 0 && under > 0).then_some((over, under))
            };
            let mut config = Vec::new();
            let value = (gst.gst_structure_get_value)(structure, c"codec_data".as_ptr());
            if !value.is_null() {
                let buffer = (gst.g_value_get_boxed)(value);
                let mut map = gst::MapInfo::empty();
                if !buffer.is_null() && (gst.gst_buffer_map)(buffer, &mut map, gst::MAP_READ) != 0 {
                    config.extend_from_slice(bytes(&map));
                    (gst.gst_buffer_unmap)(buffer, &mut map);
                }
            }
            let colorimetry = gst.string(structure, c"colorimetry");
            Some(Input {
                codec,
                config,
                width: number(c"width"),
                height: number(c"height"),
                framerate: fraction(c"framerate"),
                pixel: fraction(c"pixel-aspect-ratio"),
                colorimetry,
            })
        }
    }

    fn open(&self, inside: &mut Inside, input: Input) -> Result<(), Fail> {
        if inside.stream.is_some() && inside.input.codec == input.codec && inside.input.config == input.config {
            inside.input = input;
            return Ok(());
        }
        inside.stream = None;
        inside.input = input;
        let i = &inside.input;
        inside.stream = Some(Stream::open(&self.path, self.wake.clone(), i.codec, &i.config, i.width, i.height)?);
        inside.is_flushed = false;
        Ok(())
    }

    /// Sends the caps, if they are others, and the segment that waits for them.
    fn announce(&self, inside: &mut Inside, caps: Option<String>) {
        let gst = self.gst;
        // SAFETY: new caps and their event, which the push takes; the held segment is pushed once.
        unsafe {
            if let Some(text) = caps.filter(|c| *c != inside.caps) {
                let c = CString::new(text.clone()).expect("caps");
                let caps = (gst.gst_caps_from_string)(c.as_ptr());
                (gst.gst_pad_push_event)(self.out, (gst.gst_event_new_caps)(caps));
                (gst.gst_mini_object_unref)(caps);
                inside.caps = text;
            }
            if let Some(segment) = inside.segment.take() {
                (gst.gst_pad_push_event)(self.out, segment);
            }
        }
    }

    /// Pushes one buffer of `data` on, which it takes.
    fn push(&self, data: Vec<u8>, pts: u64, duration: u64) -> i32 {
        unsafe extern "C" fn free(data: Ptr) {
            // SAFETY: the box of `push`, given back once.
            drop(unsafe { Box::from_raw(data.cast::<Vec<u8>>()) });
        }
        let gst = self.gst;
        let size = data.len();
        let mut data = Box::new(data);
        let bytes = data.as_mut_ptr();
        // SAFETY: the bytes live in the box until `free`; the new buffer is ours to set and to push.
        unsafe {
            let buffer = (gst.gst_buffer_new_wrapped_full)(0, bytes.cast(), size, 0, size, Box::into_raw(data).cast::<c_void>(), free);
            let head = buffer.cast::<gst::Buffer>();
            (*head).pts = pts;
            (*head).duration = duration;
            (gst.gst_pad_push)(self.out, buffer)
        }
    }

    /// Pushes all that has come.
    fn give(&self, inside: &mut Inside) -> Result<i32, Fail> {
        loop {
            let Some(stream) = &mut inside.stream else { return Ok(gst::FLOW_OK) };
            let flow = match stream.take() {
                None => return Ok(gst::FLOW_OK),
                Some(Output::Picture(p)) => {
                    let (width, height) = (p.width as usize, p.height as usize);
                    let is_ten_bits = p.format == Format::I420x10;
                    let data = stream.read(&p, |planes| picture::nv12(planes.data, planes.strides, width, height, is_ten_bits))?;
                    let pts = time(p.pts);
                    let i = &inside.input;
                    let (rate, per) = i.framerate.unwrap_or((0, 1));
                    let usual = if rate > 0 { 1_000_000_000 * per as u64 / rate as u64 } else { gst::NO_TIME };
                    let duration = inside.lengths.iter().find(|l| l.0 == pts).map_or(usual, |l| l.1);
                    let color = form::stated(i.colorimetry.as_deref(), p.height, p.matrix, p.range, p.transfer);
                    let mut caps = format!("video/x-raw,format=NV12,width={width},height={height},kit-color=(string)\"{color}\"");
                    caps += &format!(",framerate=(fraction){rate}/{per}");
                    // The pixel's shape as the decoder says it, and the file's where it says none.
                    let file = i.pixel.map(|(wide, high)| (wide as u32, high as u32));
                    if let Some((wide, high)) = picture::shape(p.sar_num, p.sar_den).or(file) {
                        caps += &format!(",pixel-aspect-ratio=(fraction){wide}/{high}");
                    }
                    self.announce(inside, Some(caps));
                    self.push(data, pts, duration)
                }
                Some(Output::Sound { pts, rate, channels, layout, samples }) => {
                    let (mask, order) = picture::channels(layout, channels as usize);
                    let mut caps = format!("audio/x-raw,format=F32LE,layout=interleaved,rate={rate},channels={channels}");
                    if channels > 1 {
                        // Two channels of no known layout are left and right.
                        let mask = mask.unwrap_or(if channels == 2 { 3 } else { 0 });
                        caps += &format!(",channel-mask=(bitmask){mask:#x}");
                    }
                    let frames = samples.len() as u64 / (u64::from(channels) * 4);
                    let duration = frames * 1_000_000_000 / u64::from(rate);
                    let data = picture::reorder(samples, &order);
                    self.announce(inside, Some(caps));
                    self.push(data, time(pts), duration)
                }
            };
            if flow != gst::FLOW_OK {
                return Ok(flow);
            }
        }
    }

    /// Sends one packet, once the decoder has room for it, and pushes what has come.
    fn packet(&self, inside: &mut Inside, pts: u64, duration: u64, data: &[u8]) -> Result<i32, Fail> {
        let is_flushed = std::mem::take(&mut inside.is_flushed);
        let Some(stream) = &mut inside.stream else { return Ok(gst::FLOW_ERROR) };
        if is_flushed {
            stream.flush()?;
        }
        if pts != gst::NO_TIME && duration != gst::NO_TIME {
            if inside.lengths.len() >= LENGTHS {
                inside.lengths.pop_front();
            }
            inside.lengths.push_back((pts, duration));
        }
        stream.packet(if pts == gst::NO_TIME { NO_PTS } else { pts.min(i64::MAX as u64) as i64 }, data)?;
        loop {
            let flow = self.give(inside)?;
            let Some(stream) = &mut inside.stream else { return Ok(flow) };
            if flow != gst::FLOW_OK || (stream.can_send() && stream.is_sent()) {
                return Ok(flow);
            }
            stream.wait()?;
        }
    }

    /// The end: what the decoder holds back comes first.
    fn finish(&self, inside: &mut Inside) -> Result<(), Fail> {
        let is_flushed = std::mem::take(&mut inside.is_flushed);
        let Some(stream) = &mut inside.stream else { return Ok(()) };
        if is_flushed {
            stream.flush()?;
        }
        stream.drain()?;
        loop {
            if self.give(inside)? != gst::FLOW_OK {
                return Ok(());
            }
            let Some(stream) = &mut inside.stream else { return Ok(()) };
            if stream.is_drained() {
                return Ok(());
            }
            stream.wait()?;
        }
    }
}

impl Drop for Element {
    fn drop(&mut self) {
        if let Some(segment) = self.state.get_mut().ok().and_then(|s| s.segment.take()) {
            // SAFETY: an event that we held and never pushed.
            unsafe { (self.gst.gst_mini_object_unref)(segment.cast()) };
        }
    }
}

/// The element of a pad of ours.
unsafe fn of<'a>(gst: &Gst, pad: Ptr) -> &'a Element {
    // SAFETY: set in `make`, and the element outlives the streaming.
    unsafe { &*(gst.gst_pad_get_element_private)(pad).cast::<Element>() }
}

unsafe extern "C" fn chain(pad: Ptr, _parent: Ptr, buffer: Ptr) -> i32 {
    let Ok(gst) = gst::get() else { return gst::FLOW_ERROR };
    // SAFETY: a pad of ours; the buffer is ours to read and to give back.
    unsafe {
        let element = of(gst, pad);
        let mut inside = element.state.lock().unwrap();
        let head = buffer.cast::<gst::Buffer>();
        let (pts, duration) = ((*head).pts, (*head).duration);
        let mut map = gst::MapInfo::empty();
        let mut flow = if inside.has_failed { gst::FLOW_ERROR } else { gst::FLOW_OK };
        if flow == gst::FLOW_OK && (gst.gst_buffer_map)(buffer, &mut map, gst::MAP_READ) != 0 {
            let data = bytes(&map);
            // An empty one is no packet: the decoder would refuse the stream for it.
            if !data.is_empty() {
                flow = element.packet(&mut inside, pts, duration, data).unwrap_or_else(|fail| element.fail(&mut inside, fail));
            }
            (gst.gst_buffer_unmap)(buffer, &mut map);
        }
        (gst.gst_mini_object_unref)(buffer);
        flow
    }
}

unsafe extern "C" fn event(pad: Ptr, parent: Ptr, event: *mut gst::Event) -> i32 {
    let Ok(gst) = gst::get() else { return 0 };
    // SAFETY: a pad of ours and an event that is handed to us: kept, given on or given back once.
    unsafe {
        let element = of(gst, pad);
        match CStr::from_ptr((gst.gst_event_type_get_name)((*event).type_)).to_bytes() {
            b"caps" => {
                let mut caps = std::ptr::null_mut();
                (gst.gst_event_parse_caps)(event, &mut caps);
                let input = element.caps(caps);
                (gst.gst_mini_object_unref)(event.cast());
                let Some(input) = input else { return 0 };
                let mut inside = element.state.lock().unwrap();
                // A file that has failed is not asked about again, however often its format is said.
                if inside.has_failed {
                    return 0;
                }
                match element.open(&mut inside, input) {
                    Ok(()) => 1,
                    Err(fail) => {
                        element.fail(&mut inside, fail);
                        0
                    }
                }
            }
            b"segment" => {
                let mut inside = element.state.lock().unwrap();
                if let Some(before) = inside.segment.replace(event) {
                    (gst.gst_mini_object_unref)(before.cast());
                }
                1
            }
            b"flush-start" => {
                element.wake.flushing(true);
                (gst.gst_pad_event_default)(pad, parent, event)
            }
            b"flush-stop" => {
                {
                    let mut inside = element.state.lock().unwrap();
                    element.wake.flushing(false);
                    inside.is_flushed = inside.stream.is_some();
                    inside.lengths.clear();
                    if let Some(segment) = inside.segment.take() {
                        (gst.gst_mini_object_unref)(segment.cast());
                    }
                }
                (gst.gst_pad_event_default)(pad, parent, event)
            }
            b"eos" => {
                {
                    let mut inside = element.state.lock().unwrap();
                    if let Err(fail) = element.finish(&mut inside) {
                        element.fail(&mut inside, fail);
                    }
                    element.announce(&mut inside, None);
                }
                (gst.gst_pad_event_default)(pad, parent, event)
            }
            _ => (gst.gst_pad_event_default)(pad, parent, event),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read as _, Write as _};
    use std::os::unix::net::UnixStream;

    use super::*;
    use crate::service::protocol::{self, Request};

    #[test]
    fn a_time_below_zero_is_none() {
        assert_eq!([time(-1), time(-23_000_000), time(NO_PTS), time(0), time(40)], [gst::NO_TIME, gst::NO_TIME, gst::NO_TIME, 0, 40]);
    }

    #[test]
    fn an_empty_buffer_is_passed_over() {
        let gst = gst::get().expect("GStreamer");
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(b"{\"parameters\":{\"version\":2}}\0").unwrap();
        // SAFETY: a new pipeline's bus, and an element with a pad of the test's own, which is what `chain`
        // is given. The buffers are made as GStreamer makes them, and `chain` takes each.
        let flows = unsafe {
            let bus = (gst.gst_element_get_bus)((gst.gst_pipeline_new)(std::ptr::null()));
            let (_bin, element) = make(gst, bus, PathBuf::new()).unwrap();
            element.state.lock().unwrap().stream = Some(Stream::over(ours, element.wake.clone(), "h264", &[1], 64, 64).unwrap());
            let pad = (gst.gst_pad_new)(c"test".as_ptr(), gst::PAD_SINK);
            (gst.gst_pad_set_element_private)(pad, (&raw const *element).cast_mut().cast());

            // A buffer with no memory at all, whose map has no pointer.
            let library = libc::dlopen(c"libgstreamer-1.0.so.0".as_ptr(), libc::RTLD_NOW);
            let new = libc::dlsym(library, c"gst_buffer_new".as_ptr());
            assert!(!new.is_null());
            let new: unsafe extern "C" fn() -> Ptr = std::mem::transmute(new);
            let empty = chain(pad, std::ptr::null_mut(), new());

            unsafe extern "C" fn free(_: Ptr) {}
            static ONE: [u8; 1] = [7];
            let one = (gst.gst_buffer_new_wrapped_full)(0, ONE.as_ptr().cast_mut().cast(), 1, 0, 1, std::ptr::null_mut(), free);
            [empty, chain(pad, std::ptr::null_mut(), one)]
        };
        assert_eq!(flows, [gst::FLOW_OK; 2]);
        // The element is gone, and its stream with it: what it said is all there.
        let mut said = Vec::new();
        theirs.read_to_end(&mut said).unwrap();
        said.drain(..=said.iter().position(|b| *b == 0).unwrap());
        let mut packets = Vec::new();
        while let Ok(Some((kind, body, size))) = protocol::frame(&said, protocol::REQUEST_MAX) {
            if let Ok(Request::Packet { data, .. }) = Request::decode(kind, body) {
                packets.push(data.to_vec());
            }
            said.drain(..size);
        }
        assert_eq!(packets, [vec![7]]);
    }
}
