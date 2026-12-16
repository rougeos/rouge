//! LUKS2 through libcryptsetup, loaded at run time (as systemd loads it), so
//! the service needs no build-time link and its tests run where the library
//! is missing. Only what the service uses is declared; the declarations
//! follow libcryptsetup.h of cryptsetup 2.8.9 (freedesktop-sdk 26.08.6).
//!
//! Secrets are passed in memory, never on a command line or in a file.

use crate::steps::{Kdf, Keys, Res, VolumeKey, BAD_PASSWORD, IMAGE_MISMATCH, NOT_LUKS};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::OnceLock;

type Cd = *mut c_void;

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
const CRYPT_PBKDF_NO_BENCHMARK: u32 = 1 << 1;
const CRYPT_ACTIVATE_ALLOW_DISCARDS: u32 = 1 << 3;
const CRYPT_SLOT_ACTIVE: c_int = 2;
const CRYPT_SLOT_ACTIVE_LAST: c_int = 3;
const CRYPT_TOKEN_EXTERNAL: c_int = 4;
const CRYPT_TOKEN_EXTERNAL_UNKNOWN: c_int = 5;
const CRYPT_INACTIVE: c_int = 1;
const LUKS2_KEYSLOTS: u32 = 32;
const LUKS2_TOKENS: c_int = 32;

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
    status: unsafe extern "C" fn(Cd, *const c_char) -> c_int,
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
    if seg.get("sector_size").and_then(Value::as_u64) != Some(4096) {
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

fn sym<T>(h: *mut c_void, name: &str) -> Res<T> {
    let c = CString::new(name).expect("symbol name");
    // SAFETY: dlsym on a handle from dlopen; the pointer is turned into the
    // function type the header declares for that symbol.
    let p = unsafe { libc::dlsym(h, c.as_ptr()) };
    if p.is_null() {
        return Err(format!("libcryptsetup: no symbol {name}"));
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
        status: sym(h, "crypt_status")?,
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

fn lib() -> Res<&'static Lib> {
    static L: OnceLock<Result<Lib, String>> = OnceLock::new();
    L.get_or_init(load_lib).as_ref().map_err(|e| e.clone())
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
    }
}

/// The loop device for `image`, and the path libcryptsetup is given.
fn backing(image: &std::fs::File, name: &str) -> Res<(Option<std::fs::File>, String)> {
    let (dev, path) = crate::sys::loop_from(image, name)?;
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

    /// The same on a file by name, for the unit tests (no loop device, so no
    /// privileges needed).
    #[cfg(test)]
    pub fn open_path(path: &str) -> Res<Device> {
        let image = std::fs::File::open(path).map_err(|e| e.to_string())?;
        Device::load(image, None, path, path)
    }

    fn load(image: std::fs::File, lp: Option<std::fs::File>, dev: &str, name: &str) -> Res<Device> {
        let (cd, l) = init(dev)?;
        let d = Device { cd, path: name.to_string(), image, _loop: lp };
        let path = name;
        let t = cstr("LUKS2")?;
        // SAFETY: cd is valid; no type-specific parameters.
        let r = unsafe { (l.load)(d.cd, t.as_ptr(), std::ptr::null_mut()) };
        // EINVAL: not a LUKS2 header, or one whose copies are both damaged.
        // Anything else (an I/O error, no memory) may pass, and is reported
        // as an error to retry (final review, L1).
        if r == -libc::EINVAL {
            return Err(format!("{NOT_LUKS}: {}", err(&format!("crypt_load {path}"), r)));
        }
        if r < 0 {
            return Err(err(&format!("crypt_load {path}"), r));
        }
        check_segment(&d.header()?)?;
        Ok(d)
    }

    /// The header's JSON as libcryptsetup read it.
    fn header(&self) -> Res<serde_json::Value> {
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
        let mut params = ParamsLuks2 {
            pbkdf: std::ptr::null(),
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

    #[allow(dead_code)]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Open the volume as /dev/mapper/`name` with any slot the secret opens
    /// (discards passed down, so freed blocks go back to the partition).
    /// Returns the slot that opened.
    pub fn activate(&self, name: &str, secret: &[u8]) -> Res<u32> {
        let l = lib()?;
        let n = cstr(name)?;
        // SAFETY: valid cd, name and secret buffer.
        let r = unsafe {
            (l.activate_by_passphrase)(self.cd, n.as_ptr(), CRYPT_ANY_SLOT, secret.as_ptr().cast(), secret.len(),
                                       CRYPT_ACTIVATE_ALLOW_DISCARDS)
        };
        if r < 0 {
            return Err(pass_err(&format!("open {}", self.path), r));
        }
        Ok(r as u32)
    }

    /// Open the volume as /dev/mapper/`name` with its volume key, which the
    /// caller got from a key slot and checked (spec 26 section 18.1).
    pub fn activate_with_key(&self, name: &str, vk: &VolumeKey) -> Res<()> {
        let l = lib()?;
        let n = cstr(name)?;
        let k = vk.bytes();
        // SAFETY: valid cd, name and key buffer.
        let r = unsafe { (l.activate_by_volume_key)(self.cd, n.as_ptr(), k.as_ptr().cast(), k.len(), CRYPT_ACTIVATE_ALLOW_DISCARDS) };
        if r < 0 {
            return Err(err(&format!("open {}", self.path), r));
        }
        Ok(())
    }

    fn set_kdf(&self, kdf: Kdf) -> Res<()> {
        let l = lib()?;
        let (argon, pbkdf2, sha) = (cstr("argon2id")?, cstr("pbkdf2")?, cstr("sha256")?);
        let p = match kdf {
            // cryptsetup benchmarks argon2id to about one second, within
            // 512 MiB and 4 threads.
            Kdf::Password => PbkdfType { kind: argon.as_ptr(), hash: sha.as_ptr(), time_ms: 1000, iterations: 0,
                                         max_memory_kb: 512 * 1024, parallel_threads: 4, flags: 0 },
            // 256 random bits: a slow derivation adds nothing.
            Kdf::Recovery | Kdf::Fast => PbkdfType { kind: pbkdf2.as_ptr(), hash: sha.as_ptr(), time_ms: 0, iterations: 1000,
                                                     max_memory_kb: 0, parallel_threads: 0, flags: CRYPT_PBKDF_NO_BENCHMARK },
        };
        // SAFETY: the struct and its strings outlive the call.
        let r = unsafe { (l.set_pbkdf_type)(self.cd, &p) };
        if r < 0 {
            return Err(err("crypt_set_pbkdf_type", r));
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
        // SAFETY: buf holds `size` bytes; the secret buffer is valid.
        let r = unsafe {
            (l.volume_key_get)(self.cd, slot as c_int, buf.bytes_mut().as_mut_ptr().cast(), &mut size, secret.as_ptr().cast(), secret.len())
        };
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
        let mut area = vec![0u8; len as usize];
        self.image.read_exact_at(&mut area, off).map_err(|e| format!("read key slot {slot}: {e}"))?;
        let mut h = Sha256::new();
        h.update(b"rouge-account slot v1\n");
        h.update(reduced.to_string().as_bytes());
        h.update(b"\n");
        h.update(&area);
        Ok(crate::record::hex(&h.finalize()))
    }

    fn add_slot(&self, slot: u32, volume_key: &[u8], secret: &[u8], kdf: Kdf) -> Res<()> {
        let l = lib()?;
        self.set_kdf(kdf)?;
        // SAFETY: valid buffers of the given lengths.
        let r = unsafe {
            (l.keyslot_add_by_volume_key)(self.cd, slot as c_int, volume_key.as_ptr().cast(), volume_key.len(),
                                          secret.as_ptr().cast(), secret.len())
        };
        if r < 0 {
            return Err(err(&format!("add key slot {slot} to {}", self.path), r));
        }
        Ok(())
    }

    fn opens(&self, slot: Option<u32>, secret: &[u8]) -> Res<Option<u32>> {
        let l = lib()?;
        let s = slot.map(|s| s as c_int).unwrap_or(CRYPT_ANY_SLOT);
        // SAFETY: with no name, libcryptsetup only checks the passphrase.
        let r = unsafe { (l.activate_by_passphrase)(self.cd, std::ptr::null(), s, secret.as_ptr().cast(), secret.len(), 0) };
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
        let r = unsafe { (l.keyslot_destroy)(self.cd, slot as c_int) };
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
        self.image.sync_all().map_err(|e| format!("fsync {}: {e}", self.path))
    }
}

/// Close /dev/mapper/`name` (the loop device goes with it).
pub fn deactivate(name: &str) -> Res<()> {
    let l = lib()?;
    let n = cstr(name)?;
    // SAFETY: no context needed to close by name.
    let r = unsafe { (l.deactivate_by_name)(std::ptr::null_mut(), n.as_ptr(), 0) };
    if r < 0 {
        return Err(err(&format!("close {name}"), r));
    }
    Ok(())
}

/// Whether a mapping called `name` exists, whatever its table (a crypt
/// target, or the error target of a retirement cut short: spec 26 section
/// 6.6). Asked of the kernel by name, not of /dev/mapper, which udev keeps.
pub fn is_active(name: &str) -> bool {
    match crate::dm::state(name) {
        Ok(s) => s.is_some(),
        // The kernel did not answer: as before, libcryptsetup's view.
        Err(_) => {
            let Ok(l) = lib() else { return false };
            let Ok(n) = cstr(name) else { return false };
            // SAFETY: no context needed to ask by name.
            let st = unsafe { (l.status)(std::ptr::null_mut(), n.as_ptr()) };
            st > CRYPT_INACTIVE
        }
    }
}

/// Real libcryptsetup on an image file, where the library is installed (the
/// build machine of the image does not run these; a developer machine with
/// cryptsetup's library does). Header operations need no privileges.
#[cfg(test)]
mod tests {
    use super::*;

    fn have_lib() -> bool {
        if lib().is_err() {
            eprintln!("libcryptsetup.so.12 not found: skipped");
            return false;
        }
        true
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
