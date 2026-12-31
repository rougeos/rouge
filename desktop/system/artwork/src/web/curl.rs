//! The little of libcurl the web client uses, loaded by name before it is confined: the image has
//! the library, and nothing is needed to build.
use std::ffi::{CStr, c_char, c_int, c_long, c_void};

pub const OK: c_int = 0;
pub const ALREADY_CONNECTED: c_int = 2;
pub const INFO_RESPONSE_CODE: c_int = 0x20_0000 + 2;

pub const URL: c_int = 10_002;
pub const PROXY: c_int = 10_004;
pub const RESOLVE: c_int = 10_203;
pub const CAINFO: c_int = 10_065;
pub const CAPATH: c_int = 10_097;
pub const CAINFO_BLOB: c_int = 40_309;
pub const PROTOCOLS_STR: c_int = 10_318;
pub const WRITEDATA: c_int = 10_001;
pub const WRITEFUNCTION: c_int = 20_011;
pub const OPENSOCKETFUNCTION: c_int = 20_163;
pub const SOCKOPTFUNCTION: c_int = 20_148;
pub const SSL_CIPHER_LIST: c_int = 10_083;
pub const SSLVERSION: c_int = 32;
pub const SSLVERSION_TLS_1_2: c_long = 6;
pub const SSL_VERIFYPEER: c_int = 64;
pub const SSL_VERIFYHOST: c_int = 81;
pub const HTTP_VERSION: c_int = 84;
pub const HTTP_VERSION_1_1: c_long = 2;
pub const FOLLOWLOCATION: c_int = 52;
pub const FRESH_CONNECT: c_int = 74;
pub const FORBID_REUSE: c_int = 75;
pub const NOSIGNAL: c_int = 99;
pub const TIMEOUT_MS: c_int = 155;
pub const PATH_AS_IS: c_int = 234;
pub const MAXFILESIZE_LARGE: c_int = 30_117;
pub const NETRC: c_int = 51;
pub const HTTP_CONTENT_DECODING: c_int = 158;
pub const ALTSVC_CTRL: c_int = 286;
pub const HSTS_CTRL: c_int = 299;
/// `CURL_SOCKET_BAD`.
pub const NO_SOCKET: c_int = -1;

#[repr(C)]
pub struct Blob {
    pub data: *const c_void,
    pub length: usize,
    /// 0: not copied, so it must outlive the handle.
    pub flags: u32,
}

#[repr(C)]
pub struct Message {
    pub what: c_int,
    pub easy: *mut c_void,
    pub data: Data,
}

/// As the library has it: the result is the one set when a transfer is done.
#[repr(C)]
pub union Data {
    pub whatever: *mut c_void,
    pub result: c_int,
}

/// The functions, as the library exports them.
pub struct Curl {
    pub global_init: unsafe extern "C" fn(c_long) -> c_int,
    pub easy_init: unsafe extern "C" fn() -> *mut c_void,
    pub setopt: unsafe extern "C" fn(*mut c_void, c_int, ...) -> c_int,
    pub getinfo: unsafe extern "C" fn(*mut c_void, c_int, ...) -> c_int,
    pub slist_append: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    pub multi_init: unsafe extern "C" fn() -> *mut c_void,
    pub multi_add: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int,
    pub multi_perform: unsafe extern "C" fn(*mut c_void, *mut c_int) -> c_int,
    pub multi_poll: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, c_int, *mut c_int) -> c_int,
    pub multi_read: unsafe extern "C" fn(*mut c_void, *mut c_int) -> *const Message,
}

pub fn load() -> Option<Curl> {
    let library = unsafe { libc::dlopen(c"libcurl.so.4".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if library.is_null() {
        return None;
    }
    /// One of them by its name, as the type its field says.
    unsafe fn symbol<F: Copy>(library: *mut c_void, name: &CStr) -> Option<F> {
        let at = unsafe { libc::dlsym(library, name.as_ptr()) };
        (!at.is_null() && size_of::<F>() == size_of::<*mut c_void>()).then(|| unsafe { std::mem::transmute_copy::<*mut c_void, F>(&at) })
    }
    unsafe {
        Some(Curl {
            global_init: symbol(library, c"curl_global_init")?,
            easy_init: symbol(library, c"curl_easy_init")?,
            setopt: symbol(library, c"curl_easy_setopt")?,
            getinfo: symbol(library, c"curl_easy_getinfo")?,
            slist_append: symbol(library, c"curl_slist_append")?,
            multi_init: symbol(library, c"curl_multi_init")?,
            multi_add: symbol(library, c"curl_multi_add_handle")?,
            multi_perform: symbol(library, c"curl_multi_perform")?,
            multi_poll: symbol(library, c"curl_multi_poll")?,
            multi_read: symbol(library, c"curl_multi_info_read")?,
        })
    }
}
