//! The web client: TLS and HTTP over the one connection it was given, the body to its output. It is
//! the program started fresh, with no environment, `/` as its folder and four descriptors: its
//! request, the pipe it writes to, an error output that goes nowhere, and the connected socket. It
//! reads the certificates, sets the library up, closes itself in (confine.rs) and only then reads its
//! request and a byte from the connection.
use std::ffi::{CStr, CString, c_char, c_int, c_long, c_void};
use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use super::confine::{self, LANDLOCK_NEEDED};
use super::curl::{self, Curl};
use super::{Host, Url};

/// The first argument that makes the program the web client.
pub const ARGUMENT: &str = "web";
/// The connection's descriptor.
pub const CONNECTION: c_int = 3;
/// The most of a body, as in bytes.rs: refused early by what is announced, and counted.
const MOST: u64 = 10_000_000;
/// The most of the whole exchange; less where the run has less left.
pub(super) const LIMIT_MS: c_long = 4000;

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

/// What the parent writes: the address and, for a name, the name and the number connected to, a line
/// each. A host that is a number already needs no second line. The parent parsed all of it: none
/// holds a newline.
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
    match url.host {
        Host::Name(_) => format!("https://{host}{}\n{host}:443:{ip}\n", url.target),
        Host::Ip(_) => format!("https://{host}{}\n", url.target),
    }
}

/// Ends the process: nothing left to be run at an end, by a library or by anyone, is run, since the
/// filter would end the process for what that did.
pub fn run(settings: Settings) -> ExitCode {
    let status = if confine::leave_no_trace().and_then(|()| fetch(&settings)).is_some() { 0 } else { 1 };
    unsafe { libc::_exit(status) }
}

struct Body {
    written: u64,
}

fn fetch(settings: &Settings) -> Option<()> {
    // Times in UTC, and read now: the C library otherwise opens the zone's file at its first use,
    // which is at the certificate's check. Set before any library is loaded, since the environment
    // must not change under one.
    unsafe {
        (libc::setenv(c"TZ".as_ptr(), c"UTC0".as_ptr(), 1) == 0).then_some(())?;
        libc::tzset();
    }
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
    confine::confine(settings.landlock)?;

    let mut asked = String::new();
    std::io::stdin().take(8192).read_to_string(&mut asked).ok()?;
    let mut lines = asked.lines();
    // How long there is for the exchange, in milliseconds: what the run has left.
    let limit: c_long = lines.next()?.parse().ok()?;
    let limit = limit.clamp(1, LIMIT_MS);
    let url = CString::new(lines.next()?).ok()?;
    let pinned = match lines.next() {
        Some(line) => Some(CString::new(line).ok()?),
        None => None,
    };
    let mut body = Body { written: 0 };
    set_up(&curl, easy, &url, pinned.as_deref(), limit, &certificates, &mut body)?;
    perform(&curl, easy, multi)?;
    let mut status: c_long = 0;
    let got = unsafe { (curl.getinfo)(easy, curl::INFO_RESPONSE_CODE, &raw mut status) };
    // 200 and nothing else: a redirect is not followed.
    (got == curl::OK && status == 200 && body.written > 0).then_some(())?;
    std::io::stdout().flush().ok()
    // The process ends here: nothing of curl's is taken apart.
}

/// The library's open-socket callback: the one connection, once.
extern "C" fn open(_: *mut c_void, _: c_int, _: *mut c_void) -> c_int {
    static IS_GIVEN: AtomicBool = AtomicBool::new(false);
    if IS_GIVEN.swap(true, Ordering::Relaxed) { curl::NO_SOCKET } else { CONNECTION }
}

/// The library's write callback: the body to the output, counted. Anything but the length it was
/// given ends the exchange.
extern "C" fn write(data: *const c_char, size: usize, count: usize, into: *mut c_void) -> usize {
    let body = unsafe { &mut *into.cast::<Body>() };
    // Nothing is read for no bytes, no place or a size too large to be one.
    let Some(length) = size.checked_mul(count).filter(|length| *length > 0 && !data.is_null()) else { return 0 };
    body.written = body.written.saturating_add(length as u64);
    if body.written > MOST {
        return 0;
    }
    let data = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), length) };
    if std::io::stdout().write_all(data).is_err() { 0 } else { length }
}

fn set_up(curl: &Curl, easy: *mut c_void, url: &CString, pinned: Option<&CStr>, limit: c_long, certificates: &[u8], body: &mut Body) -> Option<()> {
    extern "C" fn opened(_: *mut c_void, _: c_int, _: c_int) -> c_int {
        curl::ALREADY_CONNECTED
    }
    let blob = curl::Blob { data: certificates.as_ptr().cast(), length: certificates.len(), flags: 0 };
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
        // The name is not looked up again here.
        if let Some(pinned) = pinned {
            let resolve = (curl.slist_append)(std::ptr::null_mut(), pinned.as_ptr());
            (!resolve.is_null()).then_some(())?;
            done(set(easy, curl::RESOLVE, resolve))?;
        }
        // No compressed answer and no `.netrc`; no Alt-Svc and no HSTS store, which are off unless
        // turned on: a build without one of them answers with an error.
        done(set(easy, curl::HTTP_CONTENT_DECODING, 0 as c_long))?;
        done(set(easy, curl::NETRC, 0 as c_long))?;
        set(easy, curl::ALTSVC_CTRL, 0 as c_long);
        set(easy, curl::HSTS_CTRL, 0 as c_long);
        done(set(easy, curl::OPENSOCKETFUNCTION, open as extern "C" fn(_, _, _) -> _))?;
        done(set(easy, curl::SOCKOPTFUNCTION, opened as extern "C" fn(_, _, _) -> _))?;
        done(set(easy, curl::FRESH_CONNECT, 1 as c_long))?;
        done(set(easy, curl::FORBID_REUSE, 1 as c_long))?;
        done(set(easy, curl::NOSIGNAL, 1 as c_long))?;
        done(set(easy, curl::TIMEOUT_MS, limit))?;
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
        // Done, with no error.
        (message.what == 1 && message.data.result == curl::OK).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_connection_is_given_once() {
        let asked = || open(std::ptr::null_mut(), 0, std::ptr::null_mut());
        assert_eq!([asked(), asked(), asked()], [CONNECTION, curl::NO_SOCKET, curl::NO_SOCKET]);
    }

    #[test]
    fn nothing_is_read_for_no_bytes() {
        let mut body = Body { written: 0 };
        let into = std::ptr::from_mut(&mut body).cast::<c_void>();
        assert_eq!(write(std::ptr::null(), 1, 0, into), 0);
        assert_eq!(write(std::ptr::null(), 1, 4, into), 0);
        assert_eq!(write(c"".as_ptr(), usize::MAX, 2, into), 0);
        assert_eq!(body.written, 0);
    }

    #[test]
    fn a_name_is_pinned_and_a_number_is_not() {
        let asked = |address: &str, ip: &str| request(&crate::web::host::parse(address).unwrap(), ip.parse().unwrap());
        assert_eq!(asked("//a.example/x", "1.2.3.4"), "https://a.example/x\na.example:443:1.2.3.4\n");
        assert_eq!(asked("//a.example/x", "2606:4700::1"), "https://a.example/x\na.example:443:[2606:4700::1]\n");
        assert_eq!(asked("//1.2.3.4/x", "1.2.3.4"), "https://1.2.3.4/x\n");
        assert_eq!(asked("//[2606:4700::1]/x", "2606:4700::1"), "https://[2606:4700::1]/x\n");
    }
}
