//! The web client: TLS and HTTP over the one connection it was given, the body to its output. It is
//! the program started fresh, with no environment, `/` as its folder and four descriptors: its
//! request, the pipe it writes to, an error output that goes nowhere, and the connected socket. It
//! reads the certificates, sets the library up, closes itself in (confine.rs) and only then reads its
//! request and a byte from the connection.
use std::ffi::{CString, c_char, c_int, c_long, c_void};
use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::confine::{self, LANDLOCK_NEEDED};
use super::curl::{self, Curl};
use super::{Host, Url};

/// The first argument that makes the program the web client.
pub const ARGUMENT: &str = "web";
/// The connection's descriptor.
pub const CONNECTION: c_int = 3;
/// The most of a body, as in bytes.rs: refused early by what is announced, and counted.
const MOST: u64 = 10_000_000;
/// The whole of the exchange. The run's own limit is above it.
const LIMIT_MS: c_long = 4000;

pub struct Settings {
    /// The system's certificates, the first of these that is there.
    pub certificates: Vec<PathBuf>,
    /// The Landlock version below which there is no client.
    pub landlock: i64,
}

impl Settings {
    pub fn shipped() -> Settings {
        let paths = ["/etc/ssl/certs/ca-certificates.crt", "/etc/pki/tls/certs/ca-bundle.crt", "/etc/ssl/cert.pem"];
        Settings { certificates: paths.map(PathBuf::from).into(), landlock: LANDLOCK_NEEDED }
    }
}

/// What the parent writes: the address, the host as the certificate names it and the number
/// connected to, a line each. The parent parsed all three: none holds a newline.
pub fn request(url: &Url, ip: IpAddr) -> String {
    let host = match &url.host {
        Host::Name(name) => name.clone(),
        Host::Ip(IpAddr::V6(ip)) => format!("[{ip}]"),
        Host::Ip(ip) => ip.to_string(),
    };
    let ip = match ip {
        IpAddr::V6(ip) => format!("[{ip}]"),
        ip => ip.to_string(),
    };
    format!("https://{host}{}\n{host}:443:{ip}\n", url.target)
}

pub fn run(settings: Settings) -> ExitCode {
    match fetch(&settings) {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}

struct Body {
    written: u64,
}

fn fetch(settings: &Settings) -> Option<()> {
    let certificates = settings.certificates.iter().find_map(|path: &PathBuf| std::fs::read(Path::new(path)).ok())?;
    let curl = curl::load()?;
    // All that opens a file, makes a descriptor or loads a part is done here, before the doors shut.
    let (easy, multi) = unsafe {
        // SSL and no Windows sockets.
        ((curl.global_init)(1) == curl::OK).then_some(())?;
        ((curl.easy_init)(), (curl.multi_init)())
    };
    if easy.is_null() || multi.is_null() {
        return None;
    }
    // Times in UTC, and read now: the C library otherwise opens the zone's file at its first use,
    // which is at the certificate's check.
    unsafe {
        (libc::setenv(c"TZ".as_ptr(), c"UTC0".as_ptr(), 1) == 0).then_some(())?;
        libc::tzset();
    }
    confine::confine(settings.landlock)?;

    let mut asked = String::new();
    std::io::stdin().take(8192).read_to_string(&mut asked).ok()?;
    let mut lines = asked.lines();
    let url = CString::new(lines.next()?).ok()?;
    let pinned = CString::new(lines.next()?).ok()?;
    let mut body = Body { written: 0 };
    set_up(&curl, easy, &url, &pinned, &certificates, &mut body)?;
    perform(&curl, easy, multi)?;
    let mut status: c_long = 0;
    let got = unsafe { (curl.getinfo)(easy, curl::INFO_RESPONSE_CODE, &raw mut status) };
    // 200 and nothing else: a redirect is not followed.
    (got == curl::OK && status == 200 && body.written > 0).then_some(())?;
    std::io::stdout().flush().ok()
    // The process ends here: nothing of curl's is taken apart.
}

fn set_up(curl: &Curl, easy: *mut c_void, url: &CString, pinned: &CString, certificates: &[u8], body: &mut Body) -> Option<()> {
    extern "C" fn open(_: *mut c_void, _: c_int, _: *mut c_void) -> c_int {
        CONNECTION
    }
    extern "C" fn opened(_: *mut c_void, _: c_int, _: c_int) -> c_int {
        curl::ALREADY_CONNECTED
    }
    extern "C" fn write(data: *const c_char, size: usize, count: usize, into: *mut c_void) -> usize {
        let body = unsafe { &mut *into.cast::<Body>() };
        let length = size * count;
        body.written += length as u64;
        let data = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), length) };
        // Anything but its length ends the exchange.
        if body.written > MOST || std::io::stdout().write_all(data).is_err() { 0 } else { length }
    }
    let blob = curl::Blob { data: certificates.as_ptr().cast(), length: certificates.len(), flags: 0 };
    let resolve = unsafe { (curl.slist_append)(std::ptr::null_mut(), pinned.as_ptr()) };
    if resolve.is_null() {
        return None;
    }
    let none: *const c_char = std::ptr::null();
    let done = |code: c_int| (code == curl::OK).then_some(());
    let set = curl.setopt;
    unsafe {
        done(set(easy, curl::URL, url.as_ptr()))?;
        done(set(easy, curl::PROTOCOLS_STR, c"https".as_ptr()))?;
        done(set(easy, curl::HTTP_VERSION, curl::HTTP_VERSION_1_1))?;
        done(set(easy, curl::PATH_AS_IS, 1 as c_long))?;
        done(set(easy, curl::FOLLOWLOCATION, 0 as c_long))?;
        // No proxy, from the environment or anywhere.
        done(set(easy, curl::PROXY, c"".as_ptr()))?;
        done(set(easy, curl::RESOLVE, resolve))?;
        done(set(easy, curl::OPENSOCKETFUNCTION, open as extern "C" fn(_, _, _) -> _))?;
        done(set(easy, curl::SOCKOPTFUNCTION, opened as extern "C" fn(_, _, _) -> _))?;
        done(set(easy, curl::FRESH_CONNECT, 1 as c_long))?;
        done(set(easy, curl::FORBID_REUSE, 1 as c_long))?;
        done(set(easy, curl::NOSIGNAL, 1 as c_long))?;
        done(set(easy, curl::TIMEOUT_MS, LIMIT_MS))?;
        done(set(easy, curl::MAXFILESIZE_LARGE, MOST as i64))?;
        done(set(easy, curl::SSLVERSION, curl::SSLVERSION_TLS_1_2))?;
        // Named here: a system's build can read the list from a file at the handshake.
        done(set(easy, curl::SSL_CIPHER_LIST, c"ECDHE+AESGCM:ECDHE+CHACHA20".as_ptr()))?;
        done(set(easy, curl::SSL_VERIFYPEER, 1 as c_long))?;
        done(set(easy, curl::SSL_VERIFYHOST, 2 as c_long))?;
        // The certificates read before, and no path that would be opened now.
        done(set(easy, curl::CAINFO, none))?;
        done(set(easy, curl::CAPATH, none))?;
        done(set(easy, curl::CAINFO_BLOB, &raw const blob))?;
        done(set(easy, curl::WRITEFUNCTION, write as extern "C" fn(_, _, _, _) -> _))?;
        done(set(easy, curl::WRITEDATA, std::ptr::from_mut(body).cast::<c_void>()))?;
    }
    Some(())
}

fn perform(curl: &Curl, easy: *mut c_void, multi: *mut c_void) -> Option<()> {
    unsafe {
        ((curl.multi_add)(multi, easy) == curl::OK).then_some(())?;
        let mut running: c_int = 1;
        while running != 0 {
            ((curl.multi_perform)(multi, &mut running) == curl::OK).then_some(())?;
            if running != 0 {
                ((curl.multi_poll)(multi, std::ptr::null_mut(), 0, 100, std::ptr::null_mut()) == curl::OK).then_some(())?;
            }
        }
        let mut left = 0;
        let message = (curl.multi_read)(multi, &mut left).as_ref()?;
        // Done, with no error: the result is the low half of the union.
        (message.what == 1 && message.data.addr() as c_int == curl::OK).then_some(())
    }
}
