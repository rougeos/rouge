//! LUKS2 through libcryptsetup, loaded at run time (as systemd loads it), so
//! the service needs no build-time link and its tests run where the library
//! is missing. Only what the service uses is declared; the declarations
//! follow libcryptsetup.h of cryptsetup 2.8.9 (freedesktop-sdk 26.08.6).
//!
//! Secrets are passed in memory, never on a command line or in a file.

use crate::slow::timed;
use crate::steps::{Kdf, Keys, Res, VolumeKey, BAD_PASSWORD, IMAGE_MISMATCH, NOT_LUKS};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::os::fd::AsRawFd;
use std::sync::OnceLock;

/// The step of a request that tries a secret on a key slot: its derivation.
const OPENING: &str = "opening a key slot";
const HEADER: &str = "reading the folder's header";

type Cd = *mut c_void;
type LogCallback = unsafe extern "C" fn(c_int, *const c_char, *mut c_void);

#[repr(C)]
struct PbkdfType {
    kind: *const c_char,
    hash: *const c_char,
    time_ms: u32,
    iterations: u32,
    max_memory_kb: u32,
    parallel_threads: u32,
    flags: u32,
}

#[repr(C)]
struct ParamsLuks2 {
    pbkdf: *const PbkdfType,
    integrity: *const c_char,
    integrity_params: *const c_void,
    data_alignment: usize,
    data_device: *const c_char,
    sector_size: u32,
    label: *const c_char,
    subsystem: *const c_char,
}

const CRYPT_ANY_SLOT: c_int = -1;
/// The numbers are used as they are given: libcryptsetup measures nothing and
/// fits nothing to the machine's memory or processors (init_pbkdf_type in its
/// lib/utils_pbkdf.c).
const CRYPT_PBKDF_NO_BENCHMARK: u32 = 1 << 1;
/// Activation flags: our own alone, and none stored in a header
/// (CRYPT_ACTIVATE_IGNORE_PERSISTENT). In particular not CRYPT_ACTIVATE_ALLOW_DISCARDS
/// (1 << 3): no discard reaches the image through the mapping, so no trim by
/// anyone can punch an open folder (D155; spec 26 section 10, "What is
/// assumed", A2).
const ACTIVATE_FLAGS: u32 = 1 << 14;
const CRYPT_SLOT_ACTIVE: c_int = 2;
const CRYPT_SLOT_ACTIVE_LAST: c_int = 3;
const CRYPT_TOKEN_EXTERNAL: c_int = 4;
const CRYPT_TOKEN_EXTERNAL_UNKNOWN: c_int = 5;
const LUKS2_KEYSLOTS: u32 = 32;
const LUKS2_TOKENS: c_int = 32;

/// A key slot's derivation: how much work one try of its secret costs.
struct Derivation {
    kind: &'static CStr,
    passes: u32,
    memory_kib: u32,
    threads: u32,
}

/// A password's slot, the same on every computer (task T1135, spec 26
/// section 4). A slot that exists keeps its own numbers, whatever they are,
/// until its password is next changed.
///
/// With the flag, libcryptsetup writes these numbers or fails: it lowers none
/// to fit the machine (`init_pbkdf_type` in its lib/utils_pbkdf.c, 2.8.9), and
/// the tests that read a new slot's header would show a later version that does
/// (`a_new_password_slot_has_the_fixed_numbers`; O2 and O4 in the image).
///
/// Until T1135 cryptsetup measured the machine at every new password and chose
/// the passes for about one second. That took 2.7 s of the 5.1 s of a creation
/// and of the 5.7 s of a password change on GitHub's x86_64 runner. With this
/// memory and these threads it chose 11 passes on the lab PC (24 processors),
/// 5 or 6 on the x86_64 runner and 11 to 14 on the aarch64 ones (4 processors
/// each).
///
/// 12 is no less than what the lab PC, a real computer, had, and about one
/// second there. One derivation takes 1.03 s on it, 1.65 s on the x86_64
/// runner, 0.9 and 1.0 s on two aarch64 ones. A sign-in makes one of them, a
/// creation two, a password change three.
///
/// Each takes the 512 MiB for as long as it runs, on a small computer too
/// (`MemoryMax` in own/rouge-accounts.service).
const PASSWORD: Derivation = Derivation { kind: c"argon2id", passes: 12, memory_kib: PASSWORD_KIB, threads: 4 };
/// The memory one password derivation takes.
pub(crate) const PASSWORD_KIB: u32 = 512 * 1024;

/// For a key that is random, at cryptsetup's minimum: a recovery key's slot
/// (256 bits), and the digest by which the header knows its volume key (512
/// bits). A slow derivation adds nothing to either, and the record's own check
/// of the volume key (`vk_check`) is one SHA-256.
const RANDOM: Derivation = Derivation { kind: c"pbkdf2", passes: 1000, memory_kib: 0, threads: 0 };

impl Derivation {
    /// As libcryptsetup takes it. With `time_ms` at 0 it refuses the numbers
    /// if the flag is ever lost, instead of measuring the machine again.
    fn pbkdf(&self) -> PbkdfType {
        PbkdfType { kind: self.kind.as_ptr(), hash: c"sha256".as_ptr(), time_ms: 0, iterations: self.passes,
                    max_memory_kb: self.memory_kib, parallel_threads: self.threads, flags: CRYPT_PBKDF_NO_BENCHMARK }
    }
}

struct Lib {
    init: unsafe extern "C" fn(*mut Cd, *const c_char) -> c_int,
    free: unsafe extern "C" fn(Cd),
    load: unsafe extern "C" fn(Cd, *const c_char, *mut c_void) -> c_int,
    format: unsafe extern "C" fn(Cd, *const c_char, *const c_char, *const c_char, *const c_char, *const c_char, usize, *mut c_void) -> c_int,
    set_pbkdf_type: unsafe extern "C" fn(Cd, *const PbkdfType) -> c_int,
    keyslot_add_by_volume_key: unsafe extern "C" fn(Cd, c_int, *const c_char, usize, *const c_char, usize) -> c_int,
    keyslot_destroy: unsafe extern "C" fn(Cd, c_int) -> c_int,
    keyslot_status: unsafe extern "C" fn(Cd, c_int) -> c_int,
    activate_by_passphrase: unsafe extern "C" fn(Cd, *const c_char, c_int, *const c_char, usize, u32) -> c_int,
    deactivate_by_name: unsafe extern "C" fn(Cd, *const c_char, u32) -> c_int,
    volume_key_get: unsafe extern "C" fn(Cd, c_int, *mut c_char, *mut usize, *const c_char, usize) -> c_int,
    token_status: unsafe extern "C" fn(Cd, c_int, *mut *const c_char) -> c_int,
    token_json_get: unsafe extern "C" fn(Cd, c_int, *mut *const c_char) -> c_int,
    token_json_set: unsafe extern "C" fn(Cd, c_int, *const c_char) -> c_int,
    get_uuid: unsafe extern "C" fn(Cd) -> *const c_char,
    set_log_callback: unsafe extern "C" fn(Cd, Option<LogCallback>, *mut c_void),
    activate_by_volume_key: unsafe extern "C" fn(Cd, *const c_char, *const c_char, usize, u32) -> c_int,
    dump_json: unsafe extern "C" fn(Cd, *mut *const c_char, u32) -> c_int,
    keyslot_area: unsafe extern "C" fn(Cd, c_int, *mut u64, *mut u64) -> c_int,
}

/// Where the data starts in our images: libcryptsetup's default LUKS2
/// header and key-slot area, 16 MiB.
const DATA_OFFSET: &str = "16777216";

/// The data segment an image of ours has, and nothing else (security
/// re-review finding 3): the slot checks bind the volume key, but the
/// segment says how that key is used, so a segment changed offline (a null
/// cipher, another offset) would mount data the account never wrote.
pub fn check_segment(hdr: &serde_json::Value) -> Res<()> {
    check_segment_of(hdr, &[4096])
}

/// The machine area's header: its data segment as we make it, and no activation
/// flags stored in it, which libcryptsetup would apply (discards among them).
pub fn check_area_header(hdr: &serde_json::Value) -> Res<()> {
    check_segment_of(hdr, &[512, 4096])?;
    if hdr["config"]["flags"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(format!("{IMAGE_MISMATCH} (flags stored in the header)"));
    }
    Ok(())
}

/// The same, with the sector sizes that the image may have.
fn check_segment_of(hdr: &serde_json::Value, sectors: &[u64]) -> Res<()> {
    use serde_json::Value;
    let bad = |what: &str| Err(format!("{IMAGE_MISMATCH} (the data segment: {what})"));
    let Some(segs) = hdr.get("segments").and_then(Value::as_object) else { return bad("none") };
    if segs.len() != 1 {
        return bad("not exactly one");
    }
    let Some(seg) = segs.get("0").and_then(Value::as_object) else { return bad("not segment 0") };
    let want = [("type", "crypt"), ("offset", DATA_OFFSET), ("size", "dynamic"), ("iv_tweak", "0"), ("encryption", "aes-xts-plain64")];
    for (k, v) in want {
        if seg.get(k).and_then(Value::as_str) != Some(v) {
            return bad(k);
        }
    }
    if !seg.get("sector_size").and_then(Value::as_u64).is_some_and(|n| sectors.contains(&n)) {
        return bad("sector_size");
    }
    let allowed = ["type", "offset", "size", "iv_tweak", "encryption", "sector_size", "flags"];
    if let Some(k) = seg.keys().find(|k| !allowed.contains(&k.as_str())) {
        return bad(k);
    }
    if seg.get("flags").and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false) {
        return bad("flags");
    }
    let req = hdr.get("config").and_then(|c| c.get("requirements"));
    if req.and_then(|r| r.get("mandatory")).and_then(Value::as_array).map(|a| !a.is_empty()).unwrap_or(false) {
        return bad("requirements");
    }
    Ok(())
}

/// The most passes a volume key's digest is checked with: libcryptsetup measures
/// them at a format, and a header from a disk may say anything.
const DIGEST_PASSES: u64 = 32 << 20;

/// 32 bytes in base64, written the one way: libcryptsetup's decoder also takes
/// spaces and new lines, and a digest of 20 bytes.
fn is_digest(s: &str) -> bool {
    s.len() == 44 && s.ends_with('=') && s.bytes().take(43).all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
}

/// Whether `slot` is one for a random key as cryptsetup and this service make
/// them, so that trying it is cheap and only the right key passes. A slot whose
/// area is encrypted with a null cipher takes any key, so the ciphers are named.
pub fn is_random_key_slot(hdr: &serde_json::Value, slot: u32) -> bool {
    let id = slot.to_string();
    let ks = &hdr["keyslots"][&id];
    let slot_is = ks["type"] == "luks2"
        && ks["key_size"] == 64
        && ks["af"]["type"] == "luks1"
        && ks["af"]["stripes"] == 4000
        && ks["af"]["hash"] == "sha256"
        && ks["area"]["type"] == "raw"
        && ks["area"]["encryption"] == "aes-xts-plain64"
        && ks["area"]["key_size"] == 64
        && ks["kdf"]["type"] == "pbkdf2"
        && ks["kdf"]["hash"] == "sha256"
        && ks["kdf"]["iterations"].as_u64().is_some_and(|n| n <= u64::from(RANDOM.passes));
    let lists = |d: &serde_json::Value| d["keyslots"].as_array().is_some_and(|a| a.iter().any(|s| *s == id.as_str()));
    let digests: Vec<_> = hdr["digests"].as_object().into_iter().flatten().map(|(_, d)| d).filter(|d| lists(d)).collect();
    slot_is
        && matches!(digests[..], [d] if d["type"] == "pbkdf2" && d["hash"] == "sha256"
            && d["segments"] == serde_json::json!(["0"])
            && d["iterations"].as_u64().is_some_and(|n| n <= DIGEST_PASSES)
            && d["digest"].as_str().is_some_and(is_digest))
}

unsafe extern "C" fn unsaid(_: c_int, _: *const c_char, _: *mut c_void) {}

/// Nothing of libcryptsetup's is printed from here on (the tool alone).
pub fn quiet() {
    if let Ok(l) = lib() {
        // SAFETY: NULL sets the default, and the callback does nothing.
        unsafe { (l.set_log_callback)(std::ptr::null_mut(), Some(unsaid), std::ptr::null_mut()) };
    }
}

pub fn sym<T>(h: *mut c_void, name: &str) -> Res<T> {
    let c = CString::new(name).expect("symbol name");
    // SAFETY: dlsym on a handle from dlopen; the pointer is turned into the
    // function type the header declares for that symbol.
    let p = unsafe { libc::dlsym(h, c.as_ptr()) };
    if p.is_null() {
        return Err(format!("a library has no symbol {name}"));
    }
    Ok(unsafe { std::mem::transmute_copy::<*mut c_void, T>(&p) })
}

fn load_lib() -> Res<Lib> {
    let name = CString::new("libcryptsetup.so.12").expect("name");
    // SAFETY: dlopen of a system library by its soname.
    let h = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if h.is_null() {
        return Err("cannot load libcryptsetup.so.12".into());
    }
    Ok(Lib {
        init: sym(h, "crypt_init")?,
        free: sym(h, "crypt_free")?,
        load: sym(h, "crypt_load")?,
        format: sym(h, "crypt_format")?,
        set_pbkdf_type: sym(h, "crypt_set_pbkdf_type")?,
        keyslot_add_by_volume_key: sym(h, "crypt_keyslot_add_by_volume_key")?,
        keyslot_destroy: sym(h, "crypt_keyslot_destroy")?,
        keyslot_status: sym(h, "crypt_keyslot_status")?,
        activate_by_passphrase: sym(h, "crypt_activate_by_passphrase")?,
        deactivate_by_name: sym(h, "crypt_deactivate_by_name")?,
        volume_key_get: sym(h, "crypt_volume_key_get")?,
        token_status: sym(h, "crypt_token_status")?,
        token_json_get: sym(h, "crypt_token_json_get")?,
        token_json_set: sym(h, "crypt_token_json_set")?,
        get_uuid: sym(h, "crypt_get_uuid")?,
        set_log_callback: sym(h, "crypt_set_log_callback")?,
        activate_by_volume_key: sym(h, "crypt_activate_by_volume_key")?,
        dump_json: sym(h, "crypt_dump_json")?,
        keyslot_area: sym(h, "crypt_keyslot_area")?,
    })
    .map(|lib| {
        // No token plugin is ever loaded: a planted header's tokens are
        // parsed by libcryptsetup alone (security re-review finding 8).
        // SAFETY: a function of the library just loaded, with no arguments.
        if let Ok(f) = sym::<unsafe extern "C" fn()>(h, "crypt_token_external_disable") {
            unsafe { f() };
        }
        lib
    })
}

/// Every way to the library, and so to a umask of the calling thread's own:
/// libdevmapper, under it, changes the umask and sets it back while it looks
/// for /dev/mapper/control, and keeps it at 0177 while it makes a missing one.
/// The process's umask is one for all threads, so another thread's new folder
/// could not be entered, and two such calls at once could leave it at 0177
/// (T2739).
fn lib() -> Res<&'static Lib> {
    own_umask()?;
    static L: OnceLock<Result<Lib, String>> = OnceLock::new();
    L.get_or_init(load_lib).as_ref().map_err(|e| e.clone())
}

/// Once a thread. A thread that it starts later shares its umask, not the
/// process's.
fn own_umask() -> Res<()> {
    thread_local!(static OWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if !OWN.get() {
        // SAFETY: the calling thread stops sharing its umask, root and
        // current folder, none of which the service changes elsewhere.
        if unsafe { libc::unshare(libc::CLONE_FS) } != 0 {
            return Err(format!("unshare: {}", std::io::Error::last_os_error()));
        }
        OWN.set(true);
    }
    Ok(())
}

fn cstr(s: &str) -> Res<CString> {
    CString::new(s).map_err(|_| format!("{s:?}: contains a NUL"))
}

fn err(what: &str, r: c_int) -> String {
    format!("{what}: {}", std::io::Error::from_raw_os_error(-r))
}

/// libcryptsetup answers -EPERM when no key slot accepts the passphrase.
fn pass_err(what: &str, r: c_int) -> String {
    if r == -libc::EPERM {
        format!("{BAD_PASSWORD}: {what}: no key slot accepts it")
    } else {
        err(what, r)
    }
}

/// Every derivation takes the turn but one known to be cheap: the header is
/// the image's, not ours to trust.
fn memory_hard(header: &serde_json::Value, slot: u32) -> bool {
    header["keyslots"][slot.to_string()]["kdf"]["type"].as_str() != Some("pbkdf2")
}

/// One LUKS2 image, its header loaded. The image is the open file the
/// caller found (never a name looked up again): libcryptsetup sees it only
/// through a loop device made from that file.
pub struct Device {
    cd: Cd,
    /// The image's name, for messages.
    path: String,
    image: std::fs::File,
    /// Held until the context is freed; the loop device goes away by itself
    /// once nothing holds it (the opened volume holds it while open).
    _loop: Option<std::fs::File>,
}

// SAFETY: a crypt_device is used by one thread at a time (the service holds
// the user's lock around every use).
unsafe impl Send for Device {}

impl Drop for Device {
    fn drop(&mut self) {
        if let Ok(l) = lib() {
            // SAFETY: cd came from crypt_init and is freed once.
            unsafe { (l.free)(self.cd) };
        }
        timed("letting a loop device go", || drop(self._loop.take()));
    }
}

/// The loop device for `image`, and the path libcryptsetup is given.
fn backing(image: &std::fs::File, name: &str) -> Res<(Option<std::fs::File>, String)> {
    // A file opened only for reading gets a device that cannot be written.
    let (dev, path) = timed("making a loop device", || crate::sys::loop_from(image, name))?;
    Ok((Some(dev), path))
}

fn init(path: &str) -> Res<(Cd, &'static Lib)> {
    let l = lib()?;
    let p = cstr(path)?;
    let mut cd: Cd = std::ptr::null_mut();
    // SAFETY: crypt_init writes a new context into cd.
    let r = unsafe { (l.init)(&mut cd, p.as_ptr()) };
    if r < 0 {
        return Err(err(&format!("crypt_init {path}"), r));
    }
    Ok((cd, l))
}

impl Device {
    /// An existing LUKS2 image, opened by the caller (see folder.rs).
    pub fn open(image: std::fs::File, name: &str) -> Res<Device> {
        let (lp, dev) = backing(&image, name)?;
        Device::load(image, lp, &dev, name)
    }

    /// The machine area's image, an open file, its header alone (no loop device
    /// until it is opened as a volume).
    pub fn open_area(image: std::fs::File) -> Res<Device> {
        let path = format!("/proc/self/fd/{}", image.as_raw_fd());
        let d = Device::load_unchecked(image, None, &path, "the machine area")?;
        check_area_header(&d.header()?)?;
        Ok(d)
    }

    /// A token written (`id` None: at a free number) or removed (`json` None).
    pub fn set_token(&self, id: Option<u32>, json: Option<&str>) -> Res<()> {
        let l = lib()?;
        let j = json.map(cstr).transpose()?;
        // SAFETY: valid cd; a NUL-terminated string, or NULL which removes.
        let r = unsafe { (l.token_json_set)(self.cd, id.map_or(-1, |i| i as c_int), j.as_ref().map_or(std::ptr::null(), |j| j.as_ptr())) };
        if r < 0 {
            return Err(err(&format!("write a token of {}", self.path), r));
        }
        Ok(())
    }

    /// The same on a file by name, for the unit tests (no loop device, so no
    /// privileges needed).
    #[cfg(test)]
    pub fn open_path(path: &str) -> Res<Device> {
        let image = std::fs::File::open(path).map_err(|e| e.to_string())?;
        Device::load(image, None, path, path)
    }

    fn load(image: std::fs::File, lp: Option<std::fs::File>, dev: &str, name: &str) -> Res<Device> {
        let d = Device::load_unchecked(image, lp, dev, name)?;
        check_segment(&d.header()?)?;
        Ok(d)
    }

    fn load_unchecked(image: std::fs::File, lp: Option<std::fs::File>, dev: &str, name: &str) -> Res<Device> {
        let (cd, l) = timed(HEADER, || init(dev))?;
        let d = Device { cd, path: name.to_string(), image, _loop: lp };
        let path = name;
        let t = cstr("LUKS2")?;
        // SAFETY: cd is valid; no type-specific parameters.
        let load = || unsafe { (l.load)(d.cd, t.as_ptr(), std::ptr::null_mut()) };
        let mut r = timed(HEADER, load);
        // EINVAL: not a LUKS2 header, or one whose copies are both damaged.
        // libcryptsetup also gives EINVAL when one copy fails with an I/O
        // error and the other does not validate, which may pass: so it
        // counts only if a second read, a moment later, says the same
        // (review M2). Anything else (an I/O error, no memory) may pass, and
        // is reported as an error to retry (final review, L1).
        if r == -libc::EINVAL {
            r = timed("reading the folder's header again", || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                load()
            });
        }
        if r == -libc::EINVAL {
            return Err(format!("{NOT_LUKS}: {}", err(&format!("crypt_load {path}"), r)));
        }
        if r < 0 {
            return Err(err(&format!("crypt_load {path}"), r));
        }
        Ok(d)
    }

    /// The header's JSON as libcryptsetup read it.
    pub fn header(&self) -> Res<serde_json::Value> {
        let l = lib()?;
        let mut j: *const c_char = std::ptr::null();
        // SAFETY: valid cd; j receives a string owned by cd.
        let r = unsafe { (l.dump_json)(self.cd, &mut j, 0) };
        if r < 0 || j.is_null() {
            return Err(err("read the header", r));
        }
        // SAFETY: a NUL-terminated string owned by cd, copied at once.
        let text = unsafe { CStr::from_ptr(j) }.to_string_lossy().into_owned();
        serde_json::from_str(&text).map_err(|e| format!("header JSON: {e}"))
    }

    /// Format `path` (an existing file) as LUKS2 with the given volume key:
    /// AES-XTS, 512-bit key, 4096-byte sectors, the label the user name.
    pub fn format(image: std::fs::File, name: &str, volume_key: &[u8], label: &str) -> Res<Device> {
        let (lp, dev) = backing(&image, name)?;
        Device::format_on(image, lp, &dev, name, volume_key, label)
    }

    #[cfg(test)]
    pub fn format_path(path: &str, volume_key: &[u8], label: &str) -> Res<Device> {
        let image = std::fs::OpenOptions::new().read(true).write(true).open(path).map_err(|e| e.to_string())?;
        Device::format_on(image, None, path, path, volume_key, label)
    }

    fn format_on(image: std::fs::File, lp: Option<std::fs::File>, dev: &str, name: &str, volume_key: &[u8], label: &str) -> Res<Device> {
        let (cd, l) = init(dev)?;
        let d = Device { cd, path: name.to_string(), image, _loop: lp };
        let path = name;
        let (t, c, m) = (cstr("LUKS2")?, cstr("aes")?, cstr("xts-plain64")?);
        let (lab, sub) = (cstr(label)?, cstr("rouge-home")?);
        // For the volume key's digest. With none given, cryptsetup measures the
        // machine for it (PBKDF2_digest_store in its
        // lib/luks2/luks2_digest_pbkdf2.c): about 1 s for a new folder, and
        // 0.06 s more at each later check of its volume key.
        let digest = RANDOM.pbkdf();
        let mut params = ParamsLuks2 {
            pbkdf: &digest,
            integrity: std::ptr::null(),
            integrity_params: std::ptr::null(),
            data_alignment: 0,
            data_device: std::ptr::null(),
            sector_size: 4096,
            label: lab.as_ptr(),
            subsystem: sub.as_ptr(),
        };
        // SAFETY: every pointer outlives the call; the key buffer holds
        // volume_key.len() bytes.
        let r = unsafe {
            (l.format)(d.cd, t.as_ptr(), c.as_ptr(), m.as_ptr(), std::ptr::null(),
                       volume_key.as_ptr().cast(), volume_key.len(), (&mut params as *mut ParamsLuks2).cast())
        };
        if r < 0 {
            return Err(err(&format!("crypt_format {path}"), r));
        }
        Ok(d)
    }

    /// The image file the device was opened from.
    pub fn image(&self) -> &std::fs::File {
        &self.image
    }

    #[allow(dead_code)]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Open the volume as /dev/mapper/`name` with any slot the secret opens
    /// (no discards passed down).
    /// Returns the slot that opened.
    pub fn activate(&self, name: &str, secret: &[u8]) -> Res<u32> {
        let l = lib()?;
        let n = cstr(name)?;
        // Any slot may be tried, so a turn whatever the slots are.
        let _turn = self.turn()?;
        // SAFETY: valid cd, name and secret buffer.
        let r = timed(OPENING, || unsafe {
            (l.activate_by_passphrase)(self.cd, n.as_ptr(), CRYPT_ANY_SLOT, secret.as_ptr().cast(), secret.len(),
                                       ACTIVATE_FLAGS)
        });
        crate::changed::ring();
        if r < 0 {
            return Err(pass_err(&format!("open {}", self.path), r));
        }
        self.unlock_loop();
        Ok(r as u32)
    }

    /// Open the volume as /dev/mapper/`name` with its volume key, which the
    /// caller got from a key slot and checked (spec 26 section 18.1).
    pub fn activate_with_key(&self, name: &str, vk: &VolumeKey) -> Res<()> {
        let l = lib()?;
        let n = cstr(name)?;
        let k = vk.bytes();
        // SAFETY: valid cd, name and key buffer.
        let r = timed("opening the volume", || unsafe {
            (l.activate_by_volume_key)(self.cd, n.as_ptr(), k.as_ptr().cast(), k.len(), ACTIVATE_FLAGS)
        });
        crate::changed::ring();
        if r < 0 {
            return Err(err(&format!("open {}", self.path), r));
        }
        self.unlock_loop();
        Ok(())
    }

    /// The volume is open and holds the loop device: udev may probe it.
    fn unlock_loop(&self) {
        if let Some(dev) = &self._loop {
            crate::sys::unlock_loop(dev);
        }
    }

    /// The turn for one derivation that takes much memory (turns.rs), for the
    /// account whose image this is.
    fn turn(&self) -> Res<crate::turns::Turn<'static>> {
        crate::turns::take(self.path.split('.').next().unwrap_or_default())
    }

    /// Whether trying a secret on `slot` takes that turn.
    fn memory_hard(&self, slot: u32) -> Res<bool> {
        Ok(memory_hard(&self.header()?, slot))
    }

    /// Add slot `slot` for `secret`, with the numbers `d`.
    fn add(&self, slot: u32, volume_key: &[u8], secret: &[u8], d: &Derivation) -> Res<()> {
        let l = lib()?;
        let _turn = (d.memory_kib > 0).then(|| self.turn()).transpose()?;
        // SAFETY: the struct outlives the call, its strings the program.
        let r = unsafe { (l.set_pbkdf_type)(self.cd, &d.pbkdf()) };
        if r < 0 {
            return Err(err("crypt_set_pbkdf_type", r));
        }
        // SAFETY: valid buffers of the given lengths.
        let r = timed("writing a key slot", || unsafe {
            (l.keyslot_add_by_volume_key)(self.cd, slot as c_int, volume_key.as_ptr().cast(), volume_key.len(),
                                          secret.as_ptr().cast(), secret.len())
        });
        if r < 0 {
            return Err(err(&format!("add key slot {slot} to {}", self.path), r));
        }
        Ok(())
    }

    fn token_id(&self) -> Res<Option<c_int>> {
        let l = lib()?;
        for t in 0..LUKS2_TOKENS {
            let mut ty: *const c_char = std::ptr::null();
            // SAFETY: valid cd; ty receives a pointer into the header.
            let st = unsafe { (l.token_status)(self.cd, t, &mut ty) };
            if (st == CRYPT_TOKEN_EXTERNAL || st == CRYPT_TOKEN_EXTERNAL_UNKNOWN) && !ty.is_null() {
                // SAFETY: a NUL-terminated string owned by libcryptsetup.
                let s = unsafe { CStr::from_ptr(ty) }.to_string_lossy();
                if s == crate::record::TOKEN_TYPE {
                    return Ok(Some(t));
                }
            }
        }
        Ok(None)
    }
}

impl Keys for Device {
    fn uuid(&self) -> String {
        let Ok(l) = lib() else { return String::new() };
        // SAFETY: valid cd; the string is owned by libcryptsetup.
        let p = unsafe { (l.get_uuid)(self.cd) };
        if p.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }

    fn active_slots(&self) -> Res<Vec<u32>> {
        let l = lib()?;
        Ok((0..LUKS2_KEYSLOTS)
            .filter(|s| {
                // SAFETY: valid cd.
                let st = unsafe { (l.keyslot_status)(self.cd, *s as c_int) };
                st == CRYPT_SLOT_ACTIVE || st == CRYPT_SLOT_ACTIVE_LAST
            })
            .collect())
    }

    fn volume_key(&self, slot: u32, secret: &[u8]) -> Res<VolumeKey> {
        let l = lib()?;
        // Zeroed when dropped, on every path.
        let mut buf = VolumeKey::new(vec![0u8; 128]);
        let mut size = 128usize;
        let _turn = self.memory_hard(slot)?.then(|| self.turn()).transpose()?;
        // SAFETY: buf holds `size` bytes; the secret buffer is valid.
        let r = timed(OPENING, || unsafe {
            (l.volume_key_get)(self.cd, slot as c_int, buf.bytes_mut().as_mut_ptr().cast(), &mut size, secret.as_ptr().cast(), secret.len())
        });
        if r < 0 {
            return Err(pass_err(&format!("slot {slot}"), r));
        }
        buf.truncate(size.min(128));
        Ok(buf)
    }

    /// Spec 26 section 18.1. The bytes hashed, in order: the text
    /// "rouge-account slot v1\n"; the slot's JSON reduced to the fields
    /// libcryptsetup never rewrites for an existing slot (its type and
    /// key_size; af: type, stripes, hash; area: type, encryption, key_size,
    /// size; kdf: type and salt, with hash and iterations for PBKDF2 or time,
    /// memory and cpus for Argon2 — the fields luks2_keyslot_repair keeps),
    /// as compact JSON with sorted keys; "\n"; then the slot's whole binary
    /// area (crypt_keyslot_area), read from the image.
    fn fingerprint(&self, slot: u32) -> Res<String> {
        use sha2::{Digest, Sha256};
        use std::os::unix::fs::FileExt;
        use serde_json::{json, Value};
        let l = lib()?;
        let hdr = self.header()?;
        let ks = &hdr["keyslots"][slot.to_string()];
        if !ks.is_object() {
            return Err(format!("key slot {slot}: not in the header"));
        }
        let pick = |o: &Value, keys: &[&str]| -> Value {
            Value::Object(keys.iter().filter_map(|k| o.get(*k).map(|v| (k.to_string(), v.clone()))).collect())
        };
        let kdf = &ks["kdf"];
        let kdf_keys: &[&str] = match kdf["type"].as_str() {
            Some("pbkdf2") => &["type", "salt", "hash", "iterations"],
            Some("argon2i") | Some("argon2id") => &["type", "salt", "time", "memory", "cpus"],
            _ => return Err(format!("key slot {slot}: unknown key derivation")),
        };
        let reduced = json!({
            "type": ks["type"], "key_size": ks["key_size"],
            "af": pick(&ks["af"], &["type", "stripes", "hash"]),
            "area": pick(&ks["area"], &["type", "encryption", "key_size", "size"]),
            "kdf": pick(kdf, kdf_keys),
        });
        let (mut off, mut len) = (0u64, 0u64);
        // SAFETY: valid cd; two output integers.
        let r = unsafe { (l.keyslot_area)(self.cd, slot as c_int, &mut off, &mut len) };
        if r < 0 {
            return Err(err(&format!("key slot {slot} area"), r));
        }
        if len == 0 || len > (16 << 20) {
            return Err(format!("key slot {slot}: area of {len} bytes"));
        }
        // Every caller holds the account's lock, as every change of a slot
        // does, through whichever loop device; a direct write drops the
        // cached pages it replaces.
        let mut area = vec![0u8; len as usize];
        timed("reading a key slot", || self.image.read_exact_at(&mut area, off)).map_err(|e| format!("read key slot {slot}: {e}"))?;
        let mut h = Sha256::new();
        h.update(b"rouge-account slot v1\n");
        h.update(reduced.to_string().as_bytes());
        h.update(b"\n");
        h.update(&area);
        Ok(crate::record::hex(&h.finalize()))
    }

    fn add_slot(&self, slot: u32, volume_key: &[u8], secret: &[u8], kdf: Kdf) -> Res<()> {
        match kdf {
            Kdf::Password => self.add(slot, volume_key, secret, &PASSWORD),
            Kdf::Recovery | Kdf::Fast => self.add(slot, volume_key, secret, &RANDOM),
        }
    }

    fn opens(&self, slot: Option<u32>, secret: &[u8]) -> Res<Option<u32>> {
        let l = lib()?;
        let s = slot.map(|s| s as c_int).unwrap_or(CRYPT_ANY_SLOT);
        let hard = match slot {
            Some(s) => self.memory_hard(s)?,
            None => {
                let header = self.header()?;
                self.active_slots()?.into_iter().any(|s| memory_hard(&header, s))
            }
        };
        let _turn = hard.then(|| self.turn()).transpose()?;
        // SAFETY: with no name, libcryptsetup only checks the passphrase.
        let r = timed(OPENING, || unsafe { (l.activate_by_passphrase)(self.cd, std::ptr::null(), s, secret.as_ptr().cast(), secret.len(), 0) });
        if r == -libc::EPERM || r == -libc::ENOENT {
            return Ok(None);
        }
        if r < 0 {
            return Err(err(&format!("check {}", self.path), r));
        }
        Ok(Some(r as u32))
    }

    fn destroy_slot(&self, slot: u32) -> Res<()> {
        let l = lib()?;
        // SAFETY: valid cd.
        let r = timed("removing a key slot", || unsafe { (l.keyslot_destroy)(self.cd, slot as c_int) });
        if r < 0 {
            return Err(err(&format!("destroy key slot {slot} of {}", self.path), r));
        }
        Ok(())
    }

    fn read_token(&self) -> Res<Option<String>> {
        let l = lib()?;
        let Some(t) = self.token_id()? else { return Ok(None) };
        let mut j: *const c_char = std::ptr::null();
        // SAFETY: valid cd; j receives a pointer into the header.
        let r = unsafe { (l.token_json_get)(self.cd, t, &mut j) };
        if r < 0 || j.is_null() {
            return Err(err("read the header copy", r));
        }
        Ok(Some(unsafe { CStr::from_ptr(j) }.to_string_lossy().into_owned()))
    }

    fn write_token(&self, json: &str) -> Res<()> {
        let l = lib()?;
        let j = cstr(json)?;
        // Replaced in place when it exists: one header write.
        let id = self.token_id()?.unwrap_or(-1);
        // SAFETY: valid cd and JSON string.
        let r = unsafe { (l.token_json_set)(self.cd, id, j.as_ptr()) };
        if r < 0 {
            return Err(err(&format!("write the header copy of {}", self.path), r));
        }
        Ok(())
    }

    fn sync(&self) -> Res<()> {
        timed("syncing the header", || self.image.sync_all()).map_err(|e| format!("fsync {}: {e}", self.path))
    }
}

/// Close /dev/mapper/`name` (the loop device goes with it).
pub fn deactivate(name: &str) -> Res<()> {
    let l = lib()?;
    let n = cstr(name)?;
    // SAFETY: no context needed to close by name.
    let r = unsafe { (l.deactivate_by_name)(std::ptr::null_mut(), n.as_ptr(), 0) };
    crate::changed::ring();
    if r < 0 {
        return Err(err(&format!("close {name}"), r));
    }
    Ok(())
}

/// Real libcryptsetup on an image file, where the library is installed. The
/// image's build has it and says so with ROUGE_NEED_CRYPTSETUP
/// (os/elements/rouge/accounts.bst): there a missing library is a failure.
/// Header operations need no privileges.
#[cfg(test)]
mod tests {
    use super::*;

    fn have_lib() -> bool {
        let r = lib();
        assert!(r.is_ok() || std::env::var_os("ROUGE_NEED_CRYPTSETUP").is_none(), "{:?}", r.err());
        r.is_ok()
    }

    /// The umask that the library changes is the calling thread's alone.
    #[test]
    fn a_thread_that_uses_the_library_has_its_own_umask() {
        let mask = || {
            let status = std::fs::read_to_string("/proc/thread-self/status").unwrap();
            status.lines().find_map(|l| l.strip_prefix("Umask:")).unwrap().trim().to_string()
        };
        let before = mask();
        std::thread::scope(|s| {
            let (used, is_used) = std::sync::mpsc::channel();
            let (seen, is_seen) = std::sync::mpsc::channel::<()>();
            s.spawn(move || {
                if have_lib() {
                    // SAFETY: a plain call, set back below.
                    let old = unsafe { libc::umask(0o137) };
                    used.send(true).unwrap();
                    is_seen.recv().unwrap();
                    // SAFETY: as above.
                    unsafe { libc::umask(old) };
                } else {
                    used.send(false).unwrap();
                }
            });
            if is_used.recv().unwrap() {
                let now = mask();
                seen.send(()).unwrap();
                assert_eq!(now, before);
            }
        });
    }

    #[test]
    #[ignore = "needs root: device-mapper (accounts-root.yml)"]
    fn what_a_header_stores_does_not_change_how_a_folder_opens() {
        let dir = crate::store::temp_dir("luks-stored");
        let (image, key) = (dir.join("x.home"), dir.join("key"));
        std::fs::File::create(&image).unwrap().set_len(64 << 20).unwrap();
        std::fs::write(&key, [7u8; 32]).unwrap();
        let name = format!("rouge-test-stored-{}", std::process::id());
        let run = |program: &str, args: &[&str]| {
            let out = std::process::Command::new(program).args(args).output().unwrap();
            assert!(out.status.success(), "{program} {args:?}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).into_owned()
        };
        let (img, k) = (image.to_str().unwrap(), key.to_str().unwrap());
        run("cryptsetup", &["luksFormat", "--type", "luks2", "-q", "--key-file", k, "--pbkdf", "pbkdf2",
                            "--pbkdf-force-iterations", "1000", "--sector-size", "4096", img]);
        run("cryptsetup", &["open", "--key-file", k, "--allow-discards", "--persistent", img, &name]);
        run("cryptsetup", &["close", &name]);
        assert!(run("cryptsetup", &["luksDump", img]).contains("allow-discards"), "nothing is stored");
        // It opens, and as a folder is opened, by either way.
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&image).unwrap();
        let dev = Device::open(file, "x").unwrap();
        for by_volume_key in [false, true] {
            if by_volume_key {
                dev.activate_with_key(&name, &dev.volume_key(0, &[7; 32]).unwrap()).unwrap();
            } else {
                dev.activate(&name, &[7; 32]).unwrap();
            }
            let table = run("dmsetup", &["table", &name]);
            deactivate(&name).unwrap();
            assert!(table.contains(" crypt ") && !table.contains("allow_discards"), "{table}");
        }
    }

    #[test]
    fn header_operations_on_a_real_image() {
        if !have_lib() {
            return;
        }
        let d = crate::store::temp_dir("luks");
        let p = d.join("x.home");
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(32 << 20).unwrap();
        drop(f);
        let path = p.to_str().unwrap();
        let vk = crate::store::random(64).unwrap();
        let dev = Device::format_path(path, &vk, "u1").unwrap();
        check_segment(&dev.header().unwrap()).unwrap();
        dev.add_slot(0, &vk, b"pw-one", Kdf::Fast).unwrap();
        dev.add_slot(1, &vk, b"recovery", Kdf::Recovery).unwrap();
        assert_eq!(dev.active_slots().unwrap(), vec![0, 1]);
        assert_eq!(dev.volume_key(0, b"pw-one").unwrap().bytes(), vk.as_slice());
        let (fp0, fp1) = (dev.fingerprint(0).unwrap(), dev.fingerprint(1).unwrap());
        assert_ne!(fp0, fp1);
        assert!(dev.volume_key(0, b"wrong").unwrap_err().starts_with(BAD_PASSWORD));
        assert!(dev.volume_key(0, b"recovery").is_err(), "slot 0 only");
        assert_eq!(dev.opens(None, b"recovery").unwrap(), Some(1));
        assert_eq!(dev.opens(None, b"nope").unwrap(), None);
        dev.write_token(r#"{"type":"rouge-account","keyslots":[],"n":1}"#).unwrap();
        dev.write_token(r#"{"type":"rouge-account","keyslots":[],"n":2}"#).unwrap();
        drop(dev);
        // Read back from disk.
        let dev = Device::open_path(path).unwrap();
        assert_eq!(dev.fingerprint(0).unwrap(), fp0, "a fingerprint changed across a token write and a reload");
        assert!(dev.read_token().unwrap().unwrap().contains("\"n\":2"));
        assert_eq!(dev.token_id().unwrap(), Some(0), "replaced in place, not added");
        dev.add_slot(2, &vk, b"pw-two", Kdf::Fast).unwrap();
        dev.add_slot(3, &vk, b"pw-one", Kdf::Fast).unwrap();
        assert_ne!(dev.fingerprint(3).unwrap(), fp0, "the same password in another slot has another fingerprint");
        dev.destroy_slot(3).unwrap();
        dev.destroy_slot(0).unwrap();
        assert_eq!(dev.fingerprint(1).unwrap(), fp1, "a fingerprint changed when other slots were added and destroyed");
        assert_eq!(dev.active_slots().unwrap(), vec![1, 2]);
        assert_eq!(dev.opens(None, b"pw-one").unwrap(), None);
        assert_eq!(dev.opens(Some(2), b"pw-two").unwrap(), Some(2));
        let uuid = dev.uuid();
        assert_eq!(uuid.len(), 36);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The numbers of slot `slot`, as the header has them.
    fn numbers(dev: &Device, slot: u32) -> (String, u64, u64, u64) {
        let kdf = &dev.header().unwrap()["keyslots"][slot.to_string()]["kdf"];
        (kdf["type"].as_str().unwrap().into(), kdf["time"].as_u64().unwrap(), kdf["memory"].as_u64().unwrap(), kdf["cpus"].as_u64().unwrap())
    }

    /// What a password's slot has: written out, so that a change of the
    /// constant is a change here too.
    fn fixed() -> (String, u64, u64, u64) {
        ("argon2id".into(), 12, 524_288, 4)
    }

    /// A slot as cryptsetup's measuring could make it before T1135, on a small
    /// computer.
    const BEFORE: Derivation = Derivation { kind: c"argon2id", passes: 5, memory_kib: 64 * 1024, threads: 2 };

    /// An image of ours in `dir`, with no slot yet: its path and volume key.
    fn image(dir: &std::path::Path) -> (String, Vec<u8>, Device) {
        let p = dir.join("x.home");
        std::fs::File::create(&p).unwrap().set_len(32 << 20).unwrap();
        let path = p.to_str().unwrap().to_string();
        let vk = crate::store::random(64).unwrap();
        let dev = Device::format_path(&path, &vk, "u1").unwrap();
        (path, vk, dev)
    }

    // T1178: a password's slot waits for the turn, a recovery key's does not.
    #[test]
    fn a_password_derivation_waits_for_the_turn() {
        use std::time::Duration;
        if !have_lib() {
            return;
        }
        let d = crate::store::temp_dir("turn");
        let (_, vk, dev) = image(&d);
        dev.add_slot(0, &vk, b"pw", Kdf::Password).unwrap();
        dev.add_slot(1, &vk, b"recovery", Kdf::Recovery).unwrap();
        let held = crate::turns::take("other").unwrap();
        let (done, ended) = std::sync::mpsc::channel();
        // On a thread of its own, so that a wait that should not be fails
        // the test instead of hanging it.
        let h = std::thread::spawn(move || {
            dev.volume_key(1, b"recovery").unwrap();
            assert_eq!(dev.opens(Some(1), b"recovery"), Ok(Some(1)));
            dev.add_slot(2, &vk, b"recovery two", Kdf::Recovery).unwrap();
            done.send(()).unwrap();
            dev.volume_key(0, b"pw").unwrap();
            done.send(()).unwrap();
        });
        ended.recv_timeout(Duration::from_secs(20)).expect("a recovery key's slot waited for the turn");
        assert_eq!(ended.recv_timeout(Duration::from_secs(8)), Err(std::sync::mpsc::RecvTimeoutError::Timeout), "derived without the turn");
        drop(held);
        ended.recv_timeout(Duration::from_secs(60)).unwrap();
        h.join().unwrap();
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn only_a_slot_known_to_be_cheap_needs_no_turn() {
        let h = serde_json::json!({"keyslots": {"0": {"kdf": {"type": "argon2id"}}, "1": {"kdf": {"type": "pbkdf2"}},
                                                "2": {"kdf": {"type": "scrypt"}}, "3": {}}});
        assert_eq!([0, 1, 2, 3, 4].map(|s| memory_hard(&h, s)), [true, false, true, true, true]);
    }

    // T1135: nobody waits for a measurement of the machine.
    #[test]
    fn nothing_is_measured() {
        for d in [&PASSWORD, &RANDOM] {
            let p = d.pbkdf();
            assert_eq!((p.flags & CRYPT_PBKDF_NO_BENCHMARK, p.time_ms, p.iterations), (CRYPT_PBKDF_NO_BENCHMARK, 0, d.passes));
        }
        if !have_lib() {
            return;
        }
        let d = crate::store::temp_dir("luks-measured");
        let (_, _, dev) = image(&d);
        assert_eq!(dev.header().unwrap()["digests"]["0"]["iterations"], 1000, "the volume key's digest");
        // Without the flag libcryptsetup refuses the numbers: it has no time
        // to measure for.
        let mut p = PASSWORD.pbkdf();
        p.flags = 0;
        // SAFETY: as in Device::add.
        assert_eq!(unsafe { (lib().unwrap().set_pbkdf_type)(dev.cd, &p) }, -libc::EINVAL);
        std::fs::remove_dir_all(&d).unwrap();
    }

    // T1135: the numbers of a new slot are the constant's.
    #[test]
    fn a_new_password_slot_has_the_fixed_numbers() {
        if !have_lib() {
            return;
        }
        let d = crate::store::temp_dir("luks-numbers");
        let (path, vk, dev) = image(&d);
        dev.add_slot(0, &vk, b"pw-one", Kdf::Password).unwrap();
        drop(dev);
        // Read back from disk.
        let dev = Device::open_path(&path).unwrap();
        assert_eq!(numbers(&dev, 0), fixed());
        assert_eq!(dev.volume_key(0, b"pw-one").unwrap().bytes(), vk.as_slice());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// One account's finished image, by its path (no loop device, so no
    /// privileges needed): what a password change asks for.
    struct OneImage(String);

    impl crate::steps::Images for OneImage {
        fn open_to_read(&self, user: &str) -> Res<Box<dyn Keys>> {
            self.open(user)
        }
        fn open(&self, _: &str) -> Res<Box<dyn Keys>> {
            Ok(Box::new(Device::open_path(&self.0)?))
        }
        fn exists(&self, _: &str) -> Res<bool> {
            Ok(true)
        }
        fn names(&self) -> Res<Vec<String>> {
            unreachable!()
        }
        fn unfinished(&self) -> Res<Vec<String>> {
            unreachable!()
        }
        fn begin(&self, _: &str, _: u64) -> Res<()> {
            unreachable!()
        }
        fn format(&self, _: &str, _: &[u8]) -> Res<Box<dyn Keys>> {
            unreachable!()
        }
        fn populate(&self, _: &str, _: &crate::record::Record, _: &[u8]) -> Res<Vec<String>> {
            unreachable!()
        }
        fn commit(&self, _: &str) -> Res<()> {
            unreachable!()
        }
        fn remove(&self, _: &str) -> Res<()> {
            unreachable!()
        }
        fn remove_unfinished(&self, _: &str) -> Res<bool> {
            unreachable!()
        }
        fn close(&self, _: &str) -> Res<bool> {
            unreachable!()
        }
    }

    /// Give the image the volume key's digest an older folder can have:
    /// PBKDF2 at 20,000 iterations, worked out here because libcryptsetup
    /// makes one only at its minimum or by measuring.
    fn older_digest(path: &str, vk: &[u8]) {
        use hmac::{Hmac, KeyInit, Mac};
        let hmac = |data: &[u8]| -> [u8; 32] {
            let mut m = <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(vk).unwrap();
            m.update(data);
            m.finalize().into_bytes().into()
        };
        let base64 = |b: &[u8]| -> String {
            const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
            b.chunks(3).flat_map(|c| {
                let n = (0..3).fold(0, |n, i| n << 8 | u32::from(*c.get(i).unwrap_or(&0)));
                (0..4).map(move |i| if i > c.len() { '=' } else { A[(n >> (18 - 6 * i) & 63) as usize] as char })
            }).collect()
        };
        let salt = [7u8; 32];
        let mut u = hmac(&[&salt[..], &1u32.to_be_bytes()].concat());
        let mut digest = u;
        for _ in 1..20_000 {
            u = hmac(&u);
            digest.iter_mut().zip(u).for_each(|(d, x)| *d ^= x);
        }
        edit_header(path, |j| {
            let d = &mut j["digests"]["0"];
            (d["iterations"], d["salt"], d["digest"]) = (20_000.into(), base64(&salt).into(), base64(&digest).into());
        });
    }

    // T1135: a folder made with other numbers opens as before, keeps them
    // while its password is the same, and gets the fixed ones when it changes.
    #[test]
    fn an_older_folder_opens_and_gets_the_numbers_at_a_password_change() {
        use crate::record::{Key, Record, KIND_PASSWORD, KIND_RECOVERY};
        use crate::steps::{authenticate, begin_request, passwd, update, vk_check, Ctx, NoHook};
        if !have_lib() {
            return;
        }
        let d = crate::store::temp_dir("luks-older");
        let area = crate::store::Area::open(&d.join("accounts")).unwrap();
        let (path, vk, dev) = image(&d);
        dev.add(0, &vk, b"pw-old", &BEFORE).unwrap();
        dev.add_slot(1, &vk, b"cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv", Kdf::Recovery).unwrap();
        drop(dev);
        older_digest(&path, &vk);
        let dev = Device::open_path(&path).unwrap();
        let key = |slot, kind: &str| Key { slot, kind: kind.into(), fp: dev.fingerprint(slot).unwrap() };
        area.write_record(&Record {
            user_name: "u1".into(), uid: 1000, gid: 1000, real_name: "U".into(), admin: true, luks_uuid: dev.uuid(),
            vk_check: vk_check(&dev.uuid(), &vk), keys: vec![key(0, KIND_PASSWORD), key(1, KIND_RECOVERY)],
            generation: 1, ..Record::default()
        }).unwrap();
        drop(dev);
        let images = OneImage(path.clone());
        let ctx = Ctx { area: &area, images: &images, hook: &NoHook, key: area.key().unwrap(), ended: &|_, _| () };
        let record = || area.read_record("u1").unwrap().unwrap();
        let signs_in = |secret: &[u8]| {
            let dev = Device::open_path(&path).unwrap();
            authenticate(&record(), &dev, secret).map(|(slot, key)| (slot, key.bytes() == vk.as_slice()))
        };

        begin_request(&ctx, "u1", false).unwrap();
        assert_eq!(signs_in(b"pw-old").unwrap(), (0, true));
        update(&ctx, "u1", |r| r.real_name = "Other".into()).unwrap();
        let digest = |dev: &Device| ["iterations", "salt", "digest"].map(|k| dev.header().unwrap()["digests"]["0"][k].clone());
        let dev = Device::open_path(&path).unwrap();
        assert_eq!(numbers(&dev, 0), ("argon2id".to_string(), 5, 65_536, 2), "a record change makes no slot");
        let before = digest(&dev);
        assert_eq!(before[0], 20_000);
        drop(dev);

        passwd(&ctx, "u1", b"pw-old", b"pw-new").unwrap();
        begin_request(&ctx, "u1", false).unwrap();
        let n = record().password_slot().unwrap();
        let dev = Device::open_path(&path).unwrap();
        assert_eq!((dev.active_slots().unwrap(), numbers(&dev, n)), (vec![1, 2], fixed()));
        assert_eq!(digest(&dev), before, "the volume key's digest is as it was made");
        drop(dev);
        assert_eq!(signs_in(b"pw-new").unwrap(), (2, true));
        assert_eq!(signs_in(b"cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv").unwrap(), (1, true));
        assert!(signs_in(b"pw-old").unwrap_err().starts_with(BAD_PASSWORD));
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The header of a fresh image of ours, as libcryptsetup 2.8 writes it.
    fn ours() -> serde_json::Value {
        serde_json::json!({"segments": {"0": {"type": "crypt", "offset": "16777216", "size": "dynamic",
                                             "iv_tweak": "0", "encryption": "aes-xts-plain64", "sector_size": 4096}},
                           "config": {"json_size": "12288", "keyslots_size": "16744448"}})
    }

    // Security re-review finding 3: a segment changed offline is refused.
    #[test]
    fn only_our_data_segment_is_accepted() {
        check_segment(&ours()).unwrap();
        let cases: Vec<(&str, serde_json::Value)> = vec![
            ("/segments/0/encryption", "cipher_null-ecb".into()),
            ("/segments/0/offset", "33554432".into()),
            ("/segments/0/iv_tweak", "1".into()),
            ("/segments/0/sector_size", 512.into()),
            ("/segments/0/size", "1048576".into()),
            ("/segments/0/type", "linear".into()),
            ("/segments/0/integrity", serde_json::json!({"type": "hmac(sha256)"})),
            ("/segments/0/flags", serde_json::json!(["backup-x"])),
            ("/segments/1", serde_json::json!({"type": "linear", "offset": "0", "size": "dynamic"})),
            ("/config/requirements", serde_json::json!({"mandatory": ["online-reencrypt-v2"]})),
        ];
        for (at, v) in cases {
            let mut h = ours();
            let (parent, key) = at.rsplit_once('/').unwrap();
            h.pointer_mut(parent).unwrap().as_object_mut().unwrap().insert(key.into(), v);
            let r = check_segment(&h);
            assert!(matches!(&r, Err(e) if e.starts_with("ImageMismatch")), "{at}: {r:?}");
        }
        let mut h = ours();
        h["segments"] = serde_json::json!({});
        assert!(check_segment(&h).is_err());
    }

    /// Change an image's LUKS2 JSON in both header copies and fix their
    /// checksums, as someone with the disk can.
    fn edit_header(path: &str, change: impl Fn(&mut serde_json::Value)) {
        use sha2::{Digest, Sha256};
        let mut f = std::fs::read(path).unwrap();
        let size = u64::from_be_bytes(f[8..16].try_into().unwrap()) as usize;
        for off in [0, size] {
            let h = &mut f[off..off + size];
            let end = h[4096..].iter().position(|&b| b == 0).unwrap() + 4096;
            let mut j: serde_json::Value = serde_json::from_slice(&h[4096..end]).unwrap();
            change(&mut j);
            let t = j.to_string().into_bytes();
            h[4096..].fill(0);
            h[4096..4096 + t.len()].copy_from_slice(&t);
            h[448..512].fill(0);
            let d = Sha256::digest(&*h);
            h[448..480].copy_from_slice(&d);
        }
        std::fs::write(path, f).unwrap();
    }

    // Security re-review finding 3, on a real header: the segment set to a
    // null cipher at another offset, both copies' checksums fixed, so
    // libcryptsetup loads it; the service refuses the image.
    #[test]
    fn a_real_header_with_a_changed_segment_is_refused() {
        if !have_lib() {
            return;
        }
        let d = crate::store::temp_dir("luks-seg");
        let p = d.join("x.home");
        std::fs::File::create(&p).unwrap().set_len(48 << 20).unwrap();
        let path = p.to_str().unwrap();
        let vk = crate::store::random(64).unwrap();
        let dev = Device::format_path(path, &vk, "u1").unwrap();
        dev.add_slot(0, &vk, b"pw", Kdf::Fast).unwrap();
        drop(dev);
        assert!(Device::open_path(path).is_ok(), "an untouched image");
        edit_header(path, |j| {
            j["segments"]["0"]["encryption"] = "cipher_null-ecb".into();
            j["segments"]["0"]["offset"] = (32u64 << 20).to_string().into();
        });
        let r = Device::open_path(path).map(|_| ());
        assert!(matches!(&r, Err(e) if e.starts_with("ImageMismatch")), "{r:?}");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
