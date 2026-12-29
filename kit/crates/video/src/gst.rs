//! The few functions of GStreamer and GLib that the player calls, loaded at run time.

use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

/// Any object of GStreamer's: an element, a pad, a sample.
pub type Ptr = *mut c_void;

/// `GstMiniObject`, as far as its size: what a message begins with.
#[repr(C)]
struct MiniObject {
    type_: usize,
    refcount: i32,
    lockstate: i32,
    flags: u32,
    functions: [Ptr; 3],
    n_qdata: u32,
    qdata: Ptr,
}

#[repr(C)]
pub struct Message {
    mini: MiniObject,
    pub type_: u32,
    timestamp: u64,
    pub src: Ptr,
}

/// `GstPadProbeInfo`, as far as its data.
#[repr(C)]
pub struct ProbeInfo {
    kind: u32,
    id: std::ffi::c_ulong,
    pub data: Ptr,
}

/// `GstEvent`, as far as its kind.
#[repr(C)]
pub struct Event {
    mini: MiniObject,
    pub type_: u32,
}

/// `GstBuffer`, as far as its times.
#[repr(C)]
pub struct Buffer {
    mini: MiniObject,
    pool: Ptr,
    pub pts: u64,
    pub dts: u64,
    pub duration: u64,
}

/// `GST_CLOCK_TIME_NONE`.
pub const NO_TIME: u64 = u64::MAX;
pub const PAD_SRC: i32 = 1;
pub const PAD_SINK: i32 = 2;
pub const FLOW_OK: i32 = 0;
pub const FLOW_FLUSHING: i32 = -2;
pub const FLOW_ERROR: i32 = -5;
/// `GstStreamError`: no decoder, and a stream that could not be decoded.
pub const STREAM_ERROR_NO_DECODER: i32 = 6;
pub const STREAM_ERROR_DECODE: i32 = 7;

#[repr(C)]
pub struct MapInfo {
    memory: Ptr,
    flags: u32,
    pub data: *const u8,
    pub size: usize,
    maxsize: usize,
    user_data: [Ptr; 4],
    reserved: [Ptr; 4],
}

impl MapInfo {
    pub fn empty() -> Self {
        // SAFETY: pointers and numbers, for which zero is a value.
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
pub struct Error {
    pub domain: u32,
    pub code: i32,
    message: *mut c_char,
}

/// `GstAppSinkCallbacks`. It is copied by its own size, which the spare fields here exceed.
#[repr(C)]
pub struct SinkCallbacks {
    pub eos: Option<unsafe extern "C" fn(Ptr, Ptr)>,
    pub new_preroll: Option<unsafe extern "C" fn(Ptr, Ptr) -> i32>,
    pub new_sample: Option<unsafe extern "C" fn(Ptr, Ptr) -> i32>,
    pub new_event: usize,
    pub propose_allocation: Option<unsafe extern "C" fn(Ptr, Ptr, Ptr) -> i32>,
    pub spare: [usize; 6],
}

pub const FORMAT_TIME: i32 = 3;
pub const SEEK_FLUSH: i32 = 1;
pub const SEEK_ACCURATE: i32 = 2;
pub const STATE_NULL: i32 = 1;
pub const STATE_READY: i32 = 2;
pub const PAD_PROBE_EVENT_DOWNSTREAM: u32 = 1 << 6;
pub const PAD_PROBE_OK: i32 = 1;
pub const STATE_PAUSED: i32 = 3;
pub const STATE_PLAYING: i32 = 4;
pub const MESSAGE_EOS: u32 = 1;
pub const MESSAGE_ERROR: u32 = 1 << 1;
pub const MESSAGE_APPLICATION: u32 = 1 << 14;
pub const MESSAGE_ASYNC_DONE: u32 = 1 << 21;
pub const MAP_READ: u32 = 1;
/// `GstStreamError`: no type found, the wrong type, no decoder.
pub const STREAM_ERRORS_OF_KIND: [i32; 3] = [4, 5, 6];
pub const AUTOPLUG_TRY: i32 = 0;
pub const AUTOPLUG_SKIP: i32 = 2;

macro_rules! functions {
    ($($name:ident($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        pub struct Gst { $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }

        fn symbols(library: Ptr) -> Result<Gst, String> {
            Ok(Gst { $($name: {
                // SAFETY: a loaded library and a name that ends in a zero.
                let symbol = unsafe { libc::dlsym(library, concat!(stringify!($name), "\0").as_ptr().cast()) };
                if symbol.is_null() {
                    return Err(concat!("GStreamer has no ", stringify!($name)).to_string());
                }
                // SAFETY: the function of this name has this signature (GStreamer 1.x, GLib 2).
                unsafe { std::mem::transmute::<Ptr, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(symbol) }
            },)* })
        }
    };
}

functions! {
    gst_init_check(Ptr, Ptr, *mut *mut Error) -> i32;
    gst_pipeline_new(*const c_char) -> Ptr;
    gst_element_factory_make(*const c_char, *const c_char) -> Ptr;
    gst_bin_add(Ptr, Ptr) -> i32;
    gst_element_link(Ptr, Ptr) -> i32;
    gst_element_get_static_pad(Ptr, *const c_char) -> Ptr;
    gst_element_sync_state_with_parent(Ptr) -> i32;
    gst_element_set_state(Ptr, i32) -> i32;
    gst_element_seek_simple(Ptr, i32, i32, i64) -> i32;
    gst_element_query_position(Ptr, i32, *mut i64) -> i32;
    gst_element_query_duration(Ptr, i32, *mut i64) -> i32;
    gst_element_get_bus(Ptr) -> Ptr;
    gst_element_get_state(Ptr, *mut i32, *mut i32, u64) -> i32;
    gst_element_get_factory(Ptr) -> Ptr;
    gst_bin_remove(Ptr, Ptr) -> i32;
    gst_bus_pop_filtered(Ptr, u32) -> *mut Message;
    gst_bus_timed_pop(Ptr, u64) -> *mut Message;
    gst_bus_post(Ptr, *mut Message) -> i32;
    gst_message_new_application(Ptr, Ptr) -> *mut Message;
    gst_message_get_structure(*mut Message) -> Ptr;
    gst_message_parse_error(*mut Message, *mut *mut Error, *mut *mut c_char);
    gst_stream_error_quark() -> u32;
    gst_structure_new_empty(*const c_char) -> Ptr;
    gst_structure_get_name(Ptr) -> *const c_char;
    gst_structure_get_int(Ptr, *const c_char, *mut i32) -> i32;
    gst_pad_get_current_caps(Ptr) -> Ptr;
    gst_pad_query_caps(Ptr, Ptr) -> Ptr;
    gst_pad_link(Ptr, Ptr) -> i32;
    gst_pad_add_probe(Ptr, u32, unsafe extern "C" fn(Ptr, *mut ProbeInfo, Ptr) -> i32, Ptr, Ptr) -> std::ffi::c_ulong;
    gst_pad_get_parent_element(Ptr) -> Ptr;
    gst_ghost_pad_get_target(Ptr) -> Ptr;
    gst_event_type_get_name(u32) -> *const c_char;
    gst_event_parse_tag(*mut Event, *mut Ptr);
    gst_tag_list_get_string(Ptr, *const c_char, *mut *mut c_char) -> i32;
    gst_structure_get_string(Ptr, *const c_char) -> *const c_char;
    gst_structure_get_boolean(Ptr, *const c_char, *mut i32) -> i32;
    gst_structure_get_fraction(Ptr, *const c_char, *mut i32, *mut i32) -> i32;
    gst_caps_to_string(Ptr) -> *mut c_char;
    gst_buffer_get_meta(Ptr, usize) -> Ptr;
    gst_buffer_find_memory(Ptr, usize, usize, *mut u32, *mut u32, *mut usize) -> i32;
    gst_buffer_peek_memory(Ptr, u32) -> Ptr;
    gst_memory_get_sizes(Ptr, *mut usize, *mut usize) -> usize;
    gst_query_add_allocation_meta(Ptr, usize, Ptr);
    gst_query_add_allocation_pool(Ptr, Ptr, u32, u32, u32);
    gst_caps_get_structure(Ptr, u32) -> Ptr;
    gst_app_sink_set_callbacks(Ptr, *const SinkCallbacks, Ptr, Option<unsafe extern "C" fn(Ptr)>);
    gst_app_sink_pull_preroll(Ptr) -> Ptr;
    gst_app_sink_pull_sample(Ptr) -> Ptr;
    gst_sample_get_buffer(Ptr) -> Ptr;
    gst_sample_get_caps(Ptr) -> Ptr;
    gst_bin_new(*const c_char) -> Ptr;
    gst_element_add_pad(Ptr, Ptr) -> i32;
    gst_element_factory_find(*const c_char) -> Ptr;
    gst_pad_new(*const c_char, i32) -> Ptr;
    gst_pad_set_chain_function_full(Ptr, unsafe extern "C" fn(Ptr, Ptr, Ptr) -> i32, Ptr, Option<unsafe extern "C" fn(Ptr)>);
    gst_pad_set_event_function_full(Ptr, unsafe extern "C" fn(Ptr, Ptr, *mut Event) -> i32, Ptr, Option<unsafe extern "C" fn(Ptr)>);
    gst_pad_set_element_private(Ptr, Ptr);
    gst_pad_get_element_private(Ptr) -> Ptr;
    gst_pad_event_default(Ptr, Ptr, *mut Event) -> i32;
    gst_pad_push(Ptr, Ptr) -> i32;
    gst_pad_push_event(Ptr, *mut Event) -> i32;
    gst_caps_from_string(*const c_char) -> Ptr;
    gst_event_new_caps(Ptr) -> *mut Event;
    gst_event_parse_caps(*mut Event, *mut Ptr);
    gst_buffer_new_wrapped_full(u32, Ptr, usize, usize, usize, Ptr, unsafe extern "C" fn(Ptr)) -> Ptr;
    gst_structure_get_value(Ptr, *const c_char) -> Ptr;
    g_value_get_boxed(Ptr) -> Ptr;
    g_error_new_literal(u32, i32, *const c_char) -> *mut Error;
    gst_message_new_error(Ptr, *mut Error, *const c_char) -> *mut Message;
    gst_buffer_map(Ptr, *mut MapInfo, u32) -> i32;
    gst_buffer_unmap(Ptr, *mut MapInfo);
    gst_mini_object_unref(Ptr);
    gst_object_ref(Ptr) -> Ptr;
    gst_object_unref(Ptr);
    gst_object_get_name(Ptr) -> *mut c_char;
    gst_util_set_object_arg(Ptr, *const c_char, *const c_char);
    g_signal_connect_data(Ptr, *const c_char, *const c_void, Ptr, Ptr, u32) -> u64;
    g_error_free(*mut Error);
    g_free(Ptr);
}

impl Gst {
    /// A text field of a structure that the caller holds.
    pub fn string(&self, structure: Ptr, name: &CStr) -> Option<String> {
        // SAFETY: the structure and what it gives live as long as the call.
        unsafe {
            let value = (self.gst_structure_get_string)(structure, name.as_ptr());
            (!value.is_null()).then(|| CStr::from_ptr(value).to_string_lossy().into_owned())
        }
    }

    /// The name of a caps' first structure: `video/x-vp9`. Empty when there is none.
    pub fn kind(&self, caps: Ptr) -> String {
        if caps.is_null() {
            return String::new();
        }
        // SAFETY: caps that the caller holds; the name lives as long as they do, and is copied.
        unsafe {
            let structure = (self.gst_caps_get_structure)(caps, 0);
            if structure.is_null() {
                return String::new();
            }
            CStr::from_ptr((self.gst_structure_get_name)(structure)).to_string_lossy().into_owned()
        }
    }
}

/// GStreamer, loaded and started on the first call; the same answer ever after.
pub fn get() -> Result<&'static Gst, String> {
    static GST: OnceLock<Result<Gst, String>> = OnceLock::new();
    GST.get_or_init(load).as_ref().map_err(Clone::clone)
}

fn load() -> Result<Gst, String> {
    // This one library needs the others (GStreamer's core, GLib), whose names are found through it.
    // SAFETY: a name that ends in a zero.
    let library = unsafe { libc::dlopen(c"libgstapp-1.0.so.0".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if library.is_null() {
        return Err("GStreamer is not there".to_string());
    }
    let gst = symbols(library)?;
    let mut error = std::ptr::null_mut();
    // SAFETY: no arguments to read; `error` takes what goes wrong.
    if unsafe { (gst.gst_init_check)(std::ptr::null_mut(), std::ptr::null_mut(), &mut error) } == 0 {
        if !error.is_null() {
            // SAFETY: GLib's own error, freed once.
            unsafe { (gst.g_error_free)(error) };
        }
        return Err("GStreamer did not start".to_string());
    }
    Ok(gst)
}
