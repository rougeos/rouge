//! The calls of Flatpak's library that the service makes, and nothing else
//! of it. Declared here by hand: the published bindings (`libflatpak`, MIT)
//! bring some forty crates for these ninety functions, and know none that
//! our own patches add (`flatpak_get_permissions_with`, patches 0006 and 0014). Every
//! `unsafe` of the service but the kernel's is in this file. No call is given
//! a cancellable: see worker.rs.
//! The declarations are Flatpak 1.18.6's (`common/flatpak-*.h`).

use crate::permissions::METADATA_MAX;
use crate::wire::{Folder, FolderLevel};
use rouge_peer::folder;
use std::cell::RefCell;
use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut, NonNull};
use std::sync::Once;

mod ffi {
    use super::*;

    #[repr(C)]
    pub struct GError {
        pub domain: u32,
        pub code: c_int,
        pub message: *mut c_char,
    }

    #[repr(C)]
    pub struct GPtrArray {
        pub pdata: *mut *mut c_void,
        pub len: c_uint,
    }

    pub type Progress = extern "C" fn(*const c_char, c_uint, c_int, *mut c_void);
    type Object = *mut c_void;
    type Text = *const c_char;
    type Failure = *mut *mut GError;
    type File = *mut c_void;
    /// A list of texts that is ours, with a null one at its end.
    pub type Texts = *mut *mut c_char;
    pub type Print = extern "C" fn(Text);

    #[repr(C)]
    pub struct GList {
        pub data: *mut c_void,
        pub next: *mut GList,
        pub previous: *mut GList,
    }

    #[link(name = "glib-2.0")]
    extern "C" {
        pub fn g_error_free(e: *mut GError);
        pub fn g_free(p: *mut c_void);
        pub fn g_quark_to_string(q: u32) -> Text;
        pub fn g_ptr_array_unref(a: *mut GPtrArray);
        pub fn g_bytes_get_data(b: *mut c_void, size: *mut usize) -> *const c_void;
        pub fn g_strfreev(texts: Texts);
        pub fn g_set_printerr_handler(f: Option<Print>) -> Option<Print>;
        pub fn g_set_print_handler(f: Option<Print>) -> Option<Print>;
        pub fn g_list_free(l: *mut GList);
        pub fn g_variant_new_from_data(kind: Text, data: *const c_void, size: usize, is_trusted: c_int, free: *const c_void, d: *mut c_void) -> *mut c_void;
        pub fn g_variant_ref_sink(v: *mut c_void) -> *mut c_void;
        pub fn g_variant_unref(v: *mut c_void);
        pub fn g_variant_get_child_value(v: *mut c_void, i: usize) -> *mut c_void;
        pub fn g_variant_lookup_value(v: *mut c_void, key: Text, kind: Text) -> *mut c_void;
        pub fn g_variant_get_string(v: *mut c_void, size: *mut usize) -> Text;
        pub fn g_variant_get_uint64(v: *mut c_void) -> u64;
        pub fn g_key_file_ref(f: File) -> File;
        pub fn g_base64_encode(data: *const u8, length: usize) -> *mut c_char;
        pub fn g_compute_checksum_for_data(kind: c_int, data: *const u8, length: usize) -> *mut c_char;
        pub fn g_key_file_new() -> File;
        pub fn g_key_file_to_data(f: File, length: *mut usize, e: Failure) -> *mut c_char;
        pub fn g_key_file_unref(f: File);
        pub fn g_key_file_load_from_data(f: File, data: Text, size: usize, flags: c_int, e: Failure) -> c_int;
        pub fn g_key_file_get_groups(f: File, n: *mut usize) -> Texts;
        pub fn g_key_file_get_keys(f: File, group: Text, n: *mut usize, e: Failure) -> Texts;
        pub fn g_key_file_get_string(f: File, group: Text, key: Text, e: Failure) -> *mut c_char;
        pub fn g_key_file_get_value(f: File, group: Text, key: Text, e: Failure) -> *mut c_char;
        pub fn g_key_file_get_string_list(f: File, group: Text, key: Text, n: *mut usize, e: Failure) -> Texts;
        pub fn g_key_file_set_value(f: File, group: Text, key: Text, value: Text);
        pub fn g_key_file_set_string_list(f: File, group: Text, key: Text, values: *const Text, n: usize);
    }
    #[link(name = "gobject-2.0")]
    extern "C" {
        pub fn g_object_ref(o: Object) -> Object;
        pub fn g_object_unref(o: Object);
        pub fn g_signal_connect_data(o: Object, signal: Text, f: *const c_void, data: *mut c_void, free: *const c_void, flags: c_int) -> std::ffi::c_ulong;
    }
    #[link(name = "gio-2.0")]
    extern "C" {
        pub fn g_file_new_for_path(path: Text) -> Object;
        pub fn g_file_get_path(f: Object) -> *mut c_char;
    }
    #[link(name = "ostree-1")]
    extern "C" {
        pub fn ostree_repo_new(path: Object) -> Object;
        pub fn ostree_repo_open(r: Object, c: Object, e: Failure) -> c_int;
        pub fn ostree_repo_resolve_rev(r: Object, name: Text, may_fail: c_int, commit: *mut *mut c_char, e: Failure) -> c_int;
        pub fn ostree_repo_has_object(r: Object, kind: c_int, commit: Text, has: *mut c_int, c: Object, e: Failure) -> c_int;
        pub fn ostree_repo_set_ref_immediate(r: Object, source: Text, piece: Text, commit: Text, c: Object, e: Failure) -> c_int;
    }
    #[link(name = "flatpak")]
    extern "C" {
        pub fn flatpak_get_default_arch() -> Text;
        pub fn flatpak_installation_new_for_path(path: Object, is_user: c_int, c: Object, e: Failure) -> Object;
        pub fn flatpak_installation_get_default_languages(i: Object, e: Failure) -> Texts;
        pub fn flatpak_installation_get_config(i: Object, key: Text, c: Object, e: Failure) -> *mut c_char;
        pub fn flatpak_installation_set_config_sync(i: Object, key: Text, value: *const c_char, c: Object, e: Failure) -> c_int;
        pub fn flatpak_installation_list_installed_refs(i: Object, c: Object, e: Failure) -> *mut GPtrArray;
        pub fn flatpak_installation_list_unused_refs(i: Object, arch: *const c_char, c: Object, e: Failure) -> *mut GPtrArray;
        pub fn flatpak_installation_list_remotes(i: Object, c: Object, e: Failure) -> *mut GPtrArray;
        pub fn flatpak_installation_list_remote_refs_sync_full(i: Object, remote: Text, flags: c_int, c: Object, e: Failure) -> *mut GPtrArray;
        pub fn flatpak_installation_list_remote_related_refs_sync(i: Object, remote: Text, r: Text, c: Object, e: Failure) -> *mut GPtrArray;
        pub fn flatpak_installation_update_appstream_full_sync(
            i: Object,
            remote: Text,
            arch: Text,
            progress: Option<Progress>,
            data: *mut c_void,
            changed: *mut c_int,
            c: Object,
            e: Failure,
        ) -> c_int;
        pub fn flatpak_remote_get_name(r: Object) -> Text;
        pub fn flatpak_remote_get_disabled(r: Object) -> c_int;
        pub fn flatpak_remote_get_default_branch(r: Object) -> *mut c_char;
        pub fn flatpak_remote_get_appstream_dir(r: Object, arch: Text) -> Object;
        pub fn flatpak_remote_get_appstream_timestamp(r: Object, arch: Text) -> Object;
        pub fn flatpak_ref_get_kind(r: Object) -> c_int;
        pub fn flatpak_ref_get_name(r: Object) -> Text;
        pub fn flatpak_ref_get_arch(r: Object) -> Text;
        pub fn flatpak_ref_get_branch(r: Object) -> Text;
        pub fn flatpak_ref_get_commit(r: Object) -> Text;
        pub fn flatpak_installed_ref_get_origin(r: Object) -> Text;
        pub fn flatpak_installed_ref_get_installed_size(r: Object) -> u64;
        pub fn flatpak_installed_ref_get_is_current(r: Object) -> c_int;
        pub fn flatpak_installed_ref_get_appdata_name(r: Object) -> Text;
        pub fn flatpak_installed_ref_get_appdata_version(r: Object) -> Text;
        pub fn flatpak_installed_ref_get_deploy_dir(r: Object) -> Text;
        pub fn flatpak_remote_ref_get_installed_size(r: Object) -> u64;
        pub fn flatpak_remote_ref_get_download_size(r: Object) -> u64;
        pub fn flatpak_remote_ref_get_metadata(r: Object) -> *mut c_void;
        pub fn flatpak_related_ref_should_download(r: Object) -> c_int;
        pub fn flatpak_related_ref_get_subpaths(r: Object) -> *const Text;
        pub fn flatpak_installed_ref_get_subpaths(r: Object) -> *const Text;
        pub fn flatpak_installation_cleanup_local_refs_sync(i: Object, c: Object, e: Failure) -> c_int;
        pub fn flatpak_installation_prune_local_repo(i: Object, c: Object, e: Failure) -> c_int;
        pub fn flatpak_transaction_new_for_installation(i: Object, c: Object, e: Failure) -> Object;
        pub fn flatpak_transaction_set_no_interaction(t: Object, is_on: c_int);
        pub fn flatpak_transaction_set_no_deploy(t: Object, is_on: c_int);
        pub fn flatpak_transaction_set_no_pull(t: Object, is_on: c_int);
        pub fn flatpak_transaction_set_disable_prune(t: Object, is_on: c_int);
        pub fn flatpak_transaction_set_disable_auto_pin(t: Object, is_on: c_int);
        pub fn flatpak_transaction_set_disable_dependencies(t: Object, is_on: c_int);
        pub fn flatpak_transaction_set_disable_related(t: Object, is_on: c_int);
        pub fn flatpak_transaction_add_dependency_source(t: Object, i: Object);
        pub fn flatpak_transaction_add_install(t: Object, remote: Text, r: Text, paths: *const Text, e: Failure) -> c_int;
        pub fn flatpak_transaction_add_update(t: Object, r: Text, paths: *const Text, commit: Text, e: Failure) -> c_int;
        pub fn flatpak_transaction_add_uninstall(t: Object, r: Text, e: Failure) -> c_int;
        pub fn flatpak_transaction_run(t: Object, c: Object, e: Failure) -> c_int;
        pub fn flatpak_transaction_get_operations(t: Object) -> *mut GList;
        pub fn flatpak_transaction_operation_get_operation_type(o: Object) -> c_int;
        pub fn flatpak_transaction_operation_get_ref(o: Object) -> Text;
        pub fn flatpak_transaction_operation_get_remote(o: Object) -> Text;
        pub fn flatpak_transaction_operation_get_commit(o: Object) -> Text;
        pub fn flatpak_transaction_operation_get_download_size(o: Object) -> u64;
        pub fn flatpak_transaction_operation_get_subpaths(o: Object) -> *const Text;
        pub fn flatpak_transaction_operation_get_metadata(o: Object) -> File;
        pub fn flatpak_transaction_progress_set_update_frequency(p: Object, milliseconds: c_uint);
        pub fn flatpak_transaction_progress_get_status(p: Object) -> *mut c_char;
        pub fn flatpak_transaction_progress_get_progress(p: Object) -> c_int;
        pub fn flatpak_get_permissions_with(app: Text, metadata: File, allowed: *const Text, gets: *mut File, refused: *mut File, e: Failure) -> c_int;
        pub fn flatpak_get_words_declared(metadata: File, e: Failure) -> Texts;
        pub fn flatpak_get_folders_declared(metadata: File, missing: *mut Texts, e: Failure) -> Texts;
    }
}

/// `FLATPAK_QUERY_FLAGS_ONLY_CACHED`.
const ONLY_CACHED: c_int = 1;

/// A GError: whose, which, and its words, for the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub domain: String,
    pub code: i32,
    pub message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({} {})", self.message, self.domain, self.code)
    }
}

/// A text of the library's that stays its own; None for a null one.
///
/// # Safety
/// `p` is null or a NUL-ended text that lives through the call.
unsafe fn text(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| CStr::from_ptr(p).to_string_lossy().into_owned())
}

/// The same for a text we were given, freed here.
///
/// # Safety
/// `p` is null or a NUL-ended text made by GLib's allocator, now ours.
unsafe fn taken(p: *mut c_char) -> Option<String> {
    let t = text(p);
    ffi::g_free(p.cast());
    t
}

/// A name for the library. A NUL cannot come this far (ids and sources are
/// checked before), and would only shorten the name.
fn name(s: &str) -> CString {
    CString::new(s.split('\0').next().unwrap_or("")).unwrap_or_default()
}

/// A call that gives null and an error, or something and none.
fn call<T>(f: impl FnOnce(*mut *mut ffi::GError) -> *mut T) -> Result<NonNull<T>, Error> {
    let mut e: *mut ffi::GError = null_mut();
    let r = f(&mut e);
    let failed = NonNull::new(e).map(|e| {
        // SAFETY: a GError the library made and gave us; read, then freed once.
        unsafe {
            let e = e.as_ptr();
            let error = Error {
                domain: text(ffi::g_quark_to_string((*e).domain)).unwrap_or_default(),
                code: (*e).code,
                message: text((*e).message).unwrap_or_default(),
            };
            ffi::g_error_free(e);
            error
        }
    });
    match (NonNull::new(r), failed) {
        (Some(r), None) => Ok(r),
        (_, Some(e)) => Err(e),
        (None, None) => Err(Error { domain: String::new(), code: 0, message: "the library gave nothing and no error".into() }),
    }
}

/// The same for a call that says yes or no.
fn did(f: impl FnOnce(*mut *mut ffi::GError) -> c_int) -> Result<(), Error> {
    let mut yes = 0u8;
    call(|e| if f(e) != 0 { &mut yes as *mut u8 } else { null_mut() }).map(drop)
}

/// A copy of what a GBytes holds, which stays its own.
///
/// # Safety
/// `b` is null or a GBytes that lives through the call.
unsafe fn bytes(b: *mut c_void) -> Vec<u8> {
    if b.is_null() {
        return Vec::new();
    }
    let mut size = 0usize;
    let data = ffi::g_bytes_get_data(b, &mut size);
    if data.is_null() || size == 0 {
        return Vec::new();
    }
    std::slice::from_raw_parts(data.cast::<u8>(), size).to_vec()
}

/// The texts of a list that is ours, which is freed.
///
/// # Safety
/// `list` is null or a list of texts made by GLib's allocator, now ours.
unsafe fn texts(list: ffi::Texts) -> Vec<String> {
    if list.is_null() {
        return Vec::new();
    }
    let all = (0..).map_while(|i| text(*list.add(i))).collect();
    ffi::g_strfreev(list);
    all
}

/// A GObject we hold one reference to.
struct Object(NonNull<c_void>);

impl Object {
    fn ptr(&self) -> *mut c_void {
        self.0.as_ptr()
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: the reference is ours, given back once.
        unsafe { ffi::g_object_unref(self.ptr()) }
    }
}

/// The objects of a GPtrArray that is ours, each with a reference of its own.
fn objects(a: NonNull<ffi::GPtrArray>) -> Vec<Object> {
    // SAFETY: the array holds `len` GObjects and is freed once, after each
    // got a reference of ours.
    unsafe {
        let (data, len) = ((*a.as_ptr()).pdata, (*a.as_ptr()).len as usize);
        let v = (0..len).filter_map(|i| NonNull::new(*data.add(i))).map(|o| {
            ffi::g_object_ref(o.as_ptr());
            Object(o)
        });
        let v = v.collect();
        ffi::g_ptr_array_unref(a.as_ptr());
        v
    }
}

/// The path of a GFile that is ours, which is freed.
fn path_of(file: *mut c_void) -> Option<PathBuf> {
    let file = Object(NonNull::new(file)?);
    // SAFETY: a GFile; the text it gives is ours to free.
    unsafe { taken(ffi::g_file_get_path(file.ptr())) }.map(PathBuf::from)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    App,
    Runtime,
}

/// A piece's name: `app/org.example.Editor/x86_64/stable`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Piece {
    pub kind: Kind,
    pub id: String,
    pub arch: String,
    pub branch: String,
}

impl Piece {
    /// A name as it is written above; None for anything else.
    pub fn read(name: &str) -> Option<Piece> {
        let (kind, rest) = name.split_once('/')?;
        let kind = match kind {
            "app" => Kind::App,
            "runtime" => Kind::Runtime,
            _ => return None,
        };
        Piece::runtime(rest).map(|p| Piece { kind, ..p })
    }

    /// A runtime as an app names it: `id/arch/branch`. Flatpak takes no
    /// other form there, so `app/id/arch/branch` is none.
    pub fn runtime(named: &str) -> Option<Piece> {
        let parts: [&str; 3] = named.split('/').collect::<Vec<_>>().try_into().ok()?;
        let [id, arch, branch] = parts.map(String::from);
        (!parts.contains(&"")).then_some(Piece { kind: Kind::Runtime, id, arch, branch })
    }

    fn of(o: &Object) -> Piece {
        // SAFETY: a live FlatpakRef; its texts are its own.
        unsafe {
            let get = |f: unsafe extern "C" fn(*mut c_void) -> *const c_char| text(f(o.ptr())).unwrap_or_default();
            Piece {
                kind: if ffi::flatpak_ref_get_kind(o.ptr()) == 0 { Kind::App } else { Kind::Runtime },
                id: get(ffi::flatpak_ref_get_name),
                arch: get(ffi::flatpak_ref_get_arch),
                branch: get(ffi::flatpak_ref_get_branch),
            }
        }
    }
}

impl std::fmt::Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = if self.kind == Kind::App { "app" } else { "runtime" };
        write!(f, "{kind}/{}/{}/{}", self.id, self.arch, self.branch)
    }
}

/// The end of a translation's name, which begins with the name of what it
/// translates.
const TRANSLATION: &str = ".Locale";
const EXTRA_LANGUAGES: &CStr = c"extra-languages";

/// An installed app or runtime.
pub struct Installed {
    pub piece: Piece,
    pub commit: String,
    pub source: String,
    /// The sizes of its files, added up when it was installed.
    pub disk: u64,
    /// Of an app's installed branches, the one that runs.
    pub is_current: bool,
    /// The parts of it that are here; all of it when empty.
    pub paths: Vec<String>,
    pub name: Option<String>,
    pub version: Option<String>,
    object: Object,
}

impl Installed {
    /// Whether these parts of it are here. None is all of it.
    pub fn has(&self, paths: &[String]) -> bool {
        self.paths.is_empty() || !paths.is_empty() && paths.iter().all(|p| self.paths.contains(p))
    }

    pub fn is_translation(&self) -> bool {
        self.piece.kind == Kind::Runtime && self.piece.id.ends_with(TRANSLATION)
    }

    /// Whether it is a translation without one of these languages: then its
    /// update takes that language too, as the same build.
    pub fn lacks(&self, languages: &[String]) -> bool {
        self.is_translation() && !self.has(languages)
    }

    /// Whether it is the translation of this app.
    pub fn translates(&self, app: &Installed) -> bool {
        let (its, of) = (&self.piece, &app.piece);
        (its.kind, of.kind, &its.arch, &its.branch, &self.source) == (Kind::Runtime, Kind::App, &of.arch, &of.branch, &app.source) && its.id.strip_suffix(TRANSLATION) == Some(&of.id)
    }

    /// The app's own file of what it is and asks for, of this very build. Read
    /// here, since the library reads the whole of it: of one that is too long
    /// there is a byte more than METADATA_MAX.
    pub fn metadata(&self) -> Result<Vec<u8>, Error> {
        use std::io::Read;
        // SAFETY: a live FlatpakInstalledRef; the text is its own.
        let folder = unsafe { text(ffi::flatpak_installed_ref_get_deploy_dir(self.object.ptr())) }.unwrap_or_default();
        let mut metadata = Vec::new();
        let read = std::fs::File::open(Path::new(&folder).join("metadata")).and_then(|f| f.take(METADATA_MAX as u64 + 1).read_to_end(&mut metadata));
        read.map(|_| metadata).map_err(|e| Error { domain: "metadata".into(), code: e.raw_os_error().unwrap_or_default(), message: e.to_string() })
    }
}

/// The largest size that is given on. A source says what it likes, and the
/// interface's numbers have a sign: one above this would make a whole answer
/// unreadable.
pub const SIZE_MAX: u64 = i64::MAX as u64;

/// An app or runtime that a source offers.
pub struct Offered {
    pub piece: Piece,
    pub commit: String,
    object: Object,
}

impl Offered {
    pub fn download(&self) -> u64 {
        // SAFETY: a live FlatpakRemoteRef, here and below.
        unsafe { ffi::flatpak_remote_ref_get_download_size(self.object.ptr()) }.min(SIZE_MAX)
    }

    pub fn disk(&self) -> u64 {
        unsafe { ffi::flatpak_remote_ref_get_installed_size(self.object.ptr()) }.min(SIZE_MAX)
    }

    /// The app's own file of what it is and asks for; empty when the source
    /// does not say.
    pub fn metadata(&self) -> Vec<u8> {
        // SAFETY: the GBytes belongs to the ref, which outlives this read.
        unsafe { bytes(ffi::flatpak_remote_ref_get_metadata(self.object.ptr())) }
    }
}

/// A source as the account has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub name: String,
    pub is_disabled: bool,
    pub default_branch: Option<String>,
    /// Its catalogue's folder, and the file whose date is the last time it
    /// was asked. Neither need exist.
    pub catalogue: PathBuf,
    pub asked: PathBuf,
}

/// Something that comes with a piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Related {
    pub piece: Piece,
    pub is_wanted: bool,
    pub is_partial: bool,
}

/// The SHA-256 of some bytes, in hex.
pub fn sha256(data: &[u8]) -> String {
    /// `G_CHECKSUM_SHA256`.
    const SHA256: c_int = 2;
    // SAFETY: the bytes and their length; the text given is ours.
    unsafe { taken(ffi::g_compute_checksum_for_data(SHA256, data.as_ptr(), data.len())).unwrap_or_default() }
}

pub fn base64(data: &[u8]) -> String {
    // SAFETY: the bytes are only read, and the text is ours to free.
    unsafe { taken(ffi::g_base64_encode(data.as_ptr(), data.len())).unwrap_or_default() }
}

/// This machine's kind, in Flatpak's words.
pub fn arch() -> String {
    // SAFETY: a text that lives as long as the process.
    unsafe { text(ffi::flatpak_get_default_arch()) }.unwrap_or_default()
}

/// What Flatpak wrote beside a build when it put it in place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    pub commit: String,
    /// When the build was made, in seconds since 1970.
    pub date: u64,
    pub version: Option<String>,
}

/// A GVariant that is ours.
struct Variant(NonNull<c_void>);

impl Drop for Variant {
    fn drop(&mut self) {
        // SAFETY: the reference is ours, given back once.
        unsafe { ffi::g_variant_unref(self.0.as_ptr()) }
    }
}

impl Build {
    /// From a build's own folder: its file `deploy`, a GVariant of the source,
    /// the commit, the parts, the size and a dictionary.
    pub fn read(folder: &Path) -> Option<Build> {
        use std::io::Read;
        let mut data = Vec::new();
        std::fs::File::open(folder.join("deploy")).ok()?.take(1 << 20).read_to_end(&mut data).ok()?;
        // SAFETY: the bytes outlive the variant, which is not trusted to be
        // well formed: what does not fit its type reads as empty. Each value
        // taken out of it is ours, and its text is copied before it goes.
        unsafe {
            let whole = ffi::g_variant_new_from_data(c"(ssasta{sv})".as_ptr(), data.as_ptr().cast(), data.len(), 0, null(), null_mut());
            let whole = Variant(NonNull::new(ffi::g_variant_ref_sink(whole))?);
            let child = |i| NonNull::new(ffi::g_variant_get_child_value(whole.0.as_ptr(), i)).map(Variant);
            let (commit, more) = (child(1)?, child(4)?);
            let find = |key: &CStr, kind: &CStr| NonNull::new(ffi::g_variant_lookup_value(more.0.as_ptr(), key.as_ptr(), kind.as_ptr())).map(Variant);
            Some(Build {
                commit: text(ffi::g_variant_get_string(commit.0.as_ptr(), null_mut())).filter(|c| !c.is_empty())?,
                date: ffi::g_variant_get_uint64(find(c"timestamp", c"t")?.0.as_ptr()).min(SIZE_MAX),
                version: find(c"appdata-version", c"s").and_then(|v| text(ffi::g_variant_get_string(v.0.as_ptr(), null_mut()))),
            })
        }
    }
}

/// From here on what the library prints for a person goes to the journal: a
/// worker's standard output carries its answers.
pub fn print_to_the_journal() {
    extern "C" fn hear(words: *const c_char) {
        // SAFETY: a text of the library's, through this call.
        let words = unsafe { text(words) }.unwrap_or_default();
        _ = std::io::Write::write_all(&mut std::io::stderr(), words.as_bytes());
    }
    // SAFETY: a function of the kind GLib calls.
    unsafe { ffi::g_set_print_handler(Some(hear)) };
}

/// Prints as the library does in the middle of its work.
#[cfg(test)]
pub fn print_as_the_library(words: &str) {
    extern "C" {
        fn g_print(format: *const c_char, ...);
    }
    // SAFETY: a format for one text, and the text.
    unsafe { g_print(c"%s\n".as_ptr(), name(words).as_ptr()) };
}

/// One place where apps are installed.
pub struct Installation(Object);

impl Installation {
    /// The one at a path, as a person's own: for that Flatpak never asks its
    /// system helper. Made anew for each call: it keeps what it read of its
    /// sources.
    pub fn at(path: &Path) -> Result<Installation, Error> {
        let path = name(&path.to_string_lossy());
        // SAFETY: never null; the reference is ours.
        let file = Object(NonNull::new(unsafe { ffi::g_file_new_for_path(path.as_ptr()) }).expect("a file"));
        call(|e| unsafe { ffi::flatpak_installation_new_for_path(file.ptr(), 1, null_mut(), e) }).map(|i| Installation(Object(i)))
    }

    /// The runtimes and extensions that nothing here needs. One that the
    /// person installed by its name in a terminal is not among them.
    pub fn unused(&self) -> Result<Vec<Piece>, Error> {
        let all = call(|e| unsafe { ffi::flatpak_installation_list_unused_refs(self.0.ptr(), null(), null_mut(), e) })?;
        Ok(objects(all).iter().map(Piece::of).collect())
    }

    /// The person's languages, as the parts of a translation. None is all of
    /// them.
    pub fn languages(&self) -> Result<Vec<String>, Error> {
        let all = call(|e| unsafe { ffi::flatpak_installation_get_default_languages(self.0.ptr(), e) })?;
        // SAFETY: a list that is ours.
        let all = unsafe { texts(all.as_ptr()) };
        // One that somebody set may have its slash already.
        Ok(all.into_iter().map(|l| if l.starts_with('/') { l } else { format!("/{l}") }).collect())
    }

    /// The languages that Flatpak fetches besides those of the session.
    pub fn extra_languages(&self) -> Result<Vec<String>, Error> {
        match call(|e| unsafe { ffi::flatpak_installation_get_config(self.0.ptr(), EXTRA_LANGUAGES.as_ptr(), null_mut(), e) }) {
            // SAFETY: a text that is ours.
            Ok(all) => Ok(unsafe { taken(all.as_ptr()) }.unwrap_or_default().split(';').filter(|l| !l.is_empty()).map(String::from).collect()),
            // G_KEY_FILE_ERROR_KEY_NOT_FOUND, or no group of Flatpak's yet.
            Err(e) if e.domain == "g-key-file-error-quark" && matches!(e.code, 3 | 4) => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }

    /// With none, the setting goes.
    pub fn set_extra_languages(&self, all: &[String]) -> Result<(), Error> {
        let value = name(&all.join(";"));
        let value = if all.is_empty() { null() } else { value.as_ptr() };
        did(|e| unsafe { ffi::flatpak_installation_set_config_sync(self.0.ptr(), EXTRA_LANGUAGES.as_ptr(), value, null_mut(), e) })
    }

    pub fn installed(&self) -> Result<Vec<Installed>, Error> {
        let all = call(|e| unsafe { ffi::flatpak_installation_list_installed_refs(self.0.ptr(), null_mut(), e) })?;
        Ok(objects(all)
            .into_iter()
            .map(|o| {
                // SAFETY: a live FlatpakInstalledRef; its texts are its own.
                unsafe {
                    let paths = ffi::flatpak_installed_ref_get_subpaths(o.ptr());
                    Installed {
                        piece: Piece::of(&o),
                        paths: if paths.is_null() { Vec::new() } else { (0..).map_while(|i| text(*paths.add(i))).collect() },
                        commit: text(ffi::flatpak_ref_get_commit(o.ptr())).unwrap_or_default(),
                        source: text(ffi::flatpak_installed_ref_get_origin(o.ptr())).unwrap_or_default(),
                        disk: ffi::flatpak_installed_ref_get_installed_size(o.ptr()).min(SIZE_MAX),
                        is_current: ffi::flatpak_installed_ref_get_is_current(o.ptr()) != 0,
                        name: text(ffi::flatpak_installed_ref_get_appdata_name(o.ptr())),
                        version: text(ffi::flatpak_installed_ref_get_appdata_version(o.ptr())),
                        object: o,
                    }
                }
            })
            .collect())
    }

    pub fn remotes(&self) -> Result<Vec<Remote>, Error> {
        let all = call(|e| unsafe { ffi::flatpak_installation_list_remotes(self.0.ptr(), null_mut(), e) })?;
        Ok(objects(all)
            .iter()
            .map(|o| {
                // SAFETY: a live FlatpakRemote; the branch's text and the two
                // GFiles are ours. A null arch is this machine's.
                unsafe {
                    Remote {
                        name: text(ffi::flatpak_remote_get_name(o.ptr())).unwrap_or_default(),
                        is_disabled: ffi::flatpak_remote_get_disabled(o.ptr()) != 0,
                        default_branch: taken(ffi::flatpak_remote_get_default_branch(o.ptr())).filter(|b| !b.is_empty()),
                        catalogue: path_of(ffi::flatpak_remote_get_appstream_dir(o.ptr(), null())).unwrap_or_default(),
                        asked: path_of(ffi::flatpak_remote_get_appstream_timestamp(o.ptr(), null())).unwrap_or_default(),
                    }
                }
            })
            .collect())
    }

    /// What a source offers: asked now, or as it answered the last time.
    pub fn offered(&self, source: &str, is_asked_now: bool) -> Result<Vec<Offered>, Error> {
        let (source, flags) = (name(source), if is_asked_now { 0 } else { ONLY_CACHED });
        let all = call(|e| unsafe {
            ffi::flatpak_installation_list_remote_refs_sync_full(self.0.ptr(), source.as_ptr(), flags, null_mut(), e)
        })?;
        Ok(objects(all)
            .into_iter()
            .map(|object| Offered {
                piece: Piece::of(&object),
                // SAFETY: a live FlatpakRef; the text is its own.
                commit: unsafe { text(ffi::flatpak_ref_get_commit(object.ptr())) }.unwrap_or_default(),
                object,
            })
            .collect())
    }

    /// What comes with a piece of a source.
    pub fn related(&self, source: &str, piece: &Piece) -> Result<Vec<Related>, Error> {
        let (source, piece) = (name(source), name(&piece.to_string()));
        let all = call(|e| unsafe {
            ffi::flatpak_installation_list_remote_related_refs_sync(self.0.ptr(), source.as_ptr(), piece.as_ptr(), null_mut(), e)
        })?;
        Ok(objects(all)
            .iter()
            .map(|o| Related {
                piece: Piece::of(o),
                // SAFETY: a live FlatpakRelatedRef; the list of paths is its
                // own, null when it is fetched whole.
                is_wanted: unsafe { ffi::flatpak_related_ref_should_download(o.ptr()) != 0 },
                is_partial: unsafe {
                    let paths = ffi::flatpak_related_ref_get_subpaths(o.ptr());
                    !paths.is_null() && !(*paths).is_null()
                },
            })
            .collect())
    }

    /// Lets go of every build that is of nothing in place. Flatpak takes none
    /// of its locks for this.
    pub fn let_go_of_the_rest(&self) -> Result<(), Error> {
        did(|e| unsafe { ffi::flatpak_installation_cleanup_local_refs_sync(self.0.ptr(), null_mut(), e) })
    }

    /// Takes away what no build needs any more. Flatpak takes `repo-lock` for
    /// it, and does nothing while somebody has it.
    pub fn prune(&self) -> Result<(), Error> {
        did(|e| unsafe { ffi::flatpak_installation_prune_local_repo(self.0.ptr(), null_mut(), e) })
    }

    /// Points Flatpak's repository at the builds that are in place again, where
    /// a newer one came and nobody put it there: `let_go_of_the_rest` takes that
    /// one. Without this it would take the one in place, and the next update
    /// would download all of the app. To be called with `repo-lock` held alone.
    pub fn let_go(&self, repo: &Path) -> Result<(), Error> {
        const COMMIT: c_int = 4;
        let path = CString::new(repo.as_os_str().as_bytes()).unwrap_or_default();
        // SAFETY: both give an object that is ours.
        let repo = unsafe { NonNull::new(ffi::g_file_new_for_path(path.as_ptr())).map(Object).and_then(|f| NonNull::new(ffi::ostree_repo_new(f.ptr())).map(Object)) };
        let Some(repo) = repo else { return Ok(()) };
        did(|e| unsafe { ffi::ostree_repo_open(repo.ptr(), null_mut(), e) })?;
        for i in self.installed()? {
            let (source, piece, commit) = (name(&i.source), name(&i.piece.to_string()), name(&i.commit));
            let (mut now, mut has) = (null_mut(), 0);
            did(|e| unsafe { ffi::ostree_repo_resolve_rev(repo.ptr(), name(&format!("{}:{}", i.source, i.piece)).as_ptr(), 1, &mut now, e) })?;
            // SAFETY: a text that is ours, or none.
            if unsafe { taken(now) }.is_none_or(|now| now == i.commit) {
                continue;
            }
            did(|e| unsafe { ffi::ostree_repo_has_object(repo.ptr(), COMMIT, commit.as_ptr(), &mut has, null_mut(), e) })?;
            if has != 0 {
                did(|e| unsafe { ffi::ostree_repo_set_ref_immediate(repo.ptr(), source.as_ptr(), piece.as_ptr(), commit.as_ptr(), null_mut(), e) })?;
            }
        }
        Ok(())
    }

    /// Fetches a source's catalogue, and says whether it is another one.
    /// `on_progress` is called on this thread, with the percent and the
    /// library's own words, which change with every byte that comes.
    pub fn refresh<F: FnMut(u32, &str)>(&self, source: &str, mut on_progress: F) -> Result<bool, Error> {
        extern "C" fn progress<F: FnMut(u32, &str)>(words: *const c_char, percent: c_uint, _: c_int, data: *mut c_void) {
            // SAFETY: `data` is the `on_progress` below, alive and lent to no
            // one else while the library's call runs; the words are its own.
            unsafe { (*data.cast::<F>())(percent, &text(words).unwrap_or_default()) }
        }
        let (source, mut changed) = (name(source), 0);
        did(|e| unsafe {
            ffi::flatpak_installation_update_appstream_full_sync(
                self.0.ptr(),
                source.as_ptr(),
                null(),
                Some(progress::<F>),
                (&mut on_progress as *mut F).cast(),
                &mut changed,
                null_mut(),
                e,
            )
        })?;
        Ok(changed != 0)
    }
}

/// What a transaction does with a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Install,
    Update,
    Remove,
}

/// One step of a transaction's plan.
pub struct Operation {
    pub act: Act,
    pub piece: Piece,
    pub source: String,
    pub commit: String,
    pub download: u64,
    /// The parts of it that are taken; all of it when empty.
    pub paths: Vec<String>,
    /// What the piece says of itself, when the source says it.
    pub metadata: Option<KeyFile>,
}

/// What a transaction asks and tells while it runs, on the thread that runs
/// it.
pub trait Watcher {
    /// A runtime that several sources have: which of them. None: no one.
    fn choose(&mut self, _sources: &[String]) -> Option<usize> {
        None
    }
    /// The whole plan, before anything of it is done. False ends it here.
    fn is_ready(&mut self, plan: &[Operation]) -> bool;
    /// Something came of this piece: how far it is, in percent.
    fn came(&mut self, _piece: &str, _percent: u32) {}
    fn failed(&mut self, piece: &str, error: &Error) -> bool;
}

/// Which half of the work a transaction does (T516).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
    /// Downloads and checks, and puts nothing in place.
    Pull,
    /// Puts in place what is here, and removes. Downloads nothing.
    Place,
}

/// Installs, updates and removals that belong together.
pub struct Transaction(Object);

/// A list of texts for the library, which copies it. An empty one is null:
/// everything.
fn paths_of(paths: &[String]) -> (Vec<CString>, Vec<*const c_char>) {
    let texts: Vec<CString> = paths.iter().map(|p| name(p)).collect();
    let list = texts.iter().map(|t| t.as_ptr()).chain([null()]).collect();
    (texts, list)
}

impl Transaction {
    /// `also` is an installation whose runtimes count as being here.
    pub fn new(installation: &Installation, half: Half, also: Option<&Installation>) -> Result<Transaction, Error> {
        let t = call(|e| unsafe { ffi::flatpak_transaction_new_for_installation(installation.0.ptr(), null_mut(), e) }).map(Object)?;
        // SAFETY: a live transaction, here and below.
        unsafe {
            ffi::flatpak_transaction_set_no_interaction(t.ptr(), 1);
            // Else a runtime that is installed by its name stays for ever.
            ffi::flatpak_transaction_set_disable_auto_pin(t.ptr(), 1);
            // Done after each job, when nothing waits between the halves.
            ffi::flatpak_transaction_set_disable_prune(t.ptr(), 1);
            match half {
                Half::Pull => ffi::flatpak_transaction_set_no_deploy(t.ptr(), 1),
                Half::Place => {
                    ffi::flatpak_transaction_set_no_pull(t.ptr(), 1);
                    // It is told each piece by its name.
                    ffi::flatpak_transaction_set_disable_related(t.ptr(), 1);
                }
            }
            if let Some(also) = also {
                ffi::flatpak_transaction_add_dependency_source(t.ptr(), also.0.ptr());
            }
        }
        Ok(Transaction(t))
    }

    pub fn install(&self, source: &str, piece: &str, paths: &[String]) -> Result<(), Error> {
        let (source, piece, (_texts, list)) = (name(source), name(piece), paths_of(paths));
        let list = if paths.is_empty() { null() } else { list.as_ptr() };
        did(|e| unsafe { ffi::flatpak_transaction_add_install(self.0.ptr(), source.as_ptr(), piece.as_ptr(), list, e) })
    }

    /// With `paths` those parts of it, or all when there is none; without, the
    /// parts that are here and those of the account's languages.
    pub fn update(&self, piece: &str, paths: Option<&[String]>) -> Result<(), Error> {
        let (piece, (_texts, list)) = (name(piece), paths_of(paths.unwrap_or_default()));
        let list = if paths.is_none() { null() } else { list.as_ptr() };
        did(|e| unsafe { ffi::flatpak_transaction_add_update(self.0.ptr(), piece.as_ptr(), list, null(), e) })
    }

    /// For a removal that takes what it is told and no more, and frees the
    /// room: no runtime that it leaves unused goes with it, and Flatpak itself
    /// drops the refs and prunes.
    pub fn for_older_copies(&self) {
        // SAFETY: a live transaction.
        unsafe {
            ffi::flatpak_transaction_set_disable_dependencies(self.0.ptr(), 1);
            ffi::flatpak_transaction_set_disable_prune(self.0.ptr(), 0);
        }
    }

    pub fn remove(&self, piece: &str) -> Result<(), Error> {
        let piece = name(piece);
        did(|e| unsafe { ffi::flatpak_transaction_add_uninstall(self.0.ptr(), piece.as_ptr(), e) })
    }

    /// The plan of a transaction that is alive.
    unsafe fn plan(transaction: *mut c_void) -> Vec<Operation> {
        let mut plan = Vec::new();
        // SAFETY: a list that is ours, of operations that are each ours; their
        // texts, their paths and their metadata are their own.
        unsafe {
            let first = ffi::flatpak_transaction_get_operations(transaction);
            let mut l = first;
            while !l.is_null() {
                if let Some(o) = NonNull::new((*l).data).map(Object) {
                    let get = |f: unsafe extern "C" fn(*mut c_void) -> *const c_char| text(f(o.ptr())).unwrap_or_default();
                    let act = match ffi::flatpak_transaction_operation_get_operation_type(o.ptr()) {
                        1 => Act::Update,
                        3 => Act::Remove,
                        _ => Act::Install,
                    };
                    let paths = ffi::flatpak_transaction_operation_get_subpaths(o.ptr());
                    let metadata = NonNull::new(ffi::flatpak_transaction_operation_get_metadata(o.ptr()));
                    // One whose name cannot be read has no commit either, and
                    // is refused by whoever reads the plan.
                    let nothing = Piece { kind: Kind::Runtime, id: String::new(), arch: String::new(), branch: String::new() };
                    plan.push(Operation {
                        act,
                        piece: Piece::read(&get(ffi::flatpak_transaction_operation_get_ref)).unwrap_or(nothing),
                        source: get(ffi::flatpak_transaction_operation_get_remote),
                        commit: get(ffi::flatpak_transaction_operation_get_commit),
                        download: ffi::flatpak_transaction_operation_get_download_size(o.ptr()).min(SIZE_MAX),
                        paths: if paths.is_null() { Vec::new() } else { (0..).map_while(|i| text(*paths.add(i))).collect() },
                        metadata: metadata.and_then(|m| NonNull::new(ffi::g_key_file_ref(m.as_ptr()))).map(KeyFile),
                    });
                }
                l = (*l).next;
            }
            ffi::g_list_free(first);
        }
        plan
    }

    /// Runs it to its end. A transaction with nothing to do ends well, and
    /// asks nothing.
    pub fn run<W: Watcher>(self, watcher: &mut W) -> Result<(), Error> {
        struct Run<'a, W> {
            watcher: &'a mut W,
            piece: String,
            words: String,
        }
        // SAFETY: each `data` below is the one `Run`, alive and lent to no one
        // else while the library's call runs. The library calls back on this
        // thread, one at a time.
        extern "C" fn choose<W: Watcher>(_: *mut c_void, _: *const c_char, _: *const c_char, sources: *const *const c_char, data: *mut c_void) -> c_int {
            unsafe {
                let sources: Vec<String> = (0..).map_while(|i| text(*sources.add(i))).collect();
                (*data.cast::<Run<W>>()).watcher.choose(&sources).map_or(-1, |i| i as c_int)
            }
        }
        extern "C" fn ready<W: Watcher>(transaction: *mut c_void, data: *mut c_void) -> c_int {
            unsafe {
                let plan = Transaction::plan(transaction);
                (*data.cast::<Run<W>>()).watcher.is_ready(&plan) as c_int
            }
        }
        extern "C" fn begin<W: Watcher>(_: *mut c_void, o: *mut c_void, progress: *mut c_void, data: *mut c_void) {
            unsafe {
                (*data.cast::<Run<W>>()).piece = text(ffi::flatpak_transaction_operation_get_ref(o)).unwrap_or_default();
                ffi::flatpak_transaction_progress_set_update_frequency(progress, 250);
                ffi::g_signal_connect_data(progress, c"changed".as_ptr(), came::<W> as *const c_void, data, null(), 0);
            }
        }
        extern "C" fn came<W: Watcher>(progress: *mut c_void, data: *mut c_void) {
            unsafe {
                let run = &mut *data.cast::<Run<W>>();
                // The library may repeat itself about a source that hangs.
                let words = taken(ffi::flatpak_transaction_progress_get_status(progress)).unwrap_or_default();
                if words != run.words {
                    run.words = words;
                    let percent = ffi::flatpak_transaction_progress_get_progress(progress).clamp(0, 100) as u32;
                    run.watcher.came(&run.piece, percent);
                }
            }
        }
        extern "C" fn failed<W: Watcher>(_: *mut c_void, o: *mut c_void, e: *const ffi::GError, _: c_int, data: *mut c_void) -> c_int {
            unsafe {
                let error = Error {
                    domain: text(ffi::g_quark_to_string((*e).domain)).unwrap_or_default(),
                    code: (*e).code,
                    message: text((*e).message).unwrap_or_default(),
                };
                let piece = text(ffi::flatpak_transaction_operation_get_ref(o)).unwrap_or_default();
                (*data.cast::<Run<W>>()).watcher.failed(&piece, &error) as c_int
            }
        }
        let mut run = Run { watcher, piece: String::new(), words: String::new() };
        // Dropped before `run`, which its handlers point at.
        let transaction = self;
        let data = (&mut run as *mut Run<W>).cast();
        let on = |signal: &CStr, f: *const c_void| unsafe { ffi::g_signal_connect_data(transaction.0.ptr(), signal.as_ptr(), f, data, null(), 0) };
        on(c"choose-remote-for-ref", choose::<W> as *const c_void);
        on(c"ready", ready::<W> as *const c_void);
        on(c"new-operation", begin::<W> as *const c_void);
        on(c"operation-error", failed::<W> as *const c_void);
        did(|e| unsafe { ffi::flatpak_transaction_run(transaction.0.ptr(), null_mut(), e) })
    }
}

/// A GLib key file: what an app says of itself, or the library of what it
/// may do. Its texts are copied out; what is written into it is copied in.
pub struct KeyFile(NonNull<c_void>);

impl Drop for KeyFile {
    fn drop(&mut self) {
        // SAFETY: the reference is ours, given back once.
        unsafe { ffi::g_key_file_unref(self.0.as_ptr()) }
    }
}

impl KeyFile {
    /// One with nothing in it.
    pub fn new() -> KeyFile {
        // SAFETY: never null, and ours.
        KeyFile(NonNull::new(unsafe { ffi::g_key_file_new() }).expect("a key file"))
    }

    pub fn read(data: &[u8]) -> Result<KeyFile, Error> {
        KeyFile::load(data, 0)
    }

    /// With the lines of every language: else only those of this program's own
    /// are there.
    pub fn with_translations(data: &[u8]) -> Result<KeyFile, Error> {
        const G_KEY_FILE_KEEP_TRANSLATIONS: c_int = 1 << 1;
        KeyFile::load(data, G_KEY_FILE_KEEP_TRANSLATIONS)
    }

    fn load(data: &[u8], flags: c_int) -> Result<KeyFile, Error> {
        let file = KeyFile::new();
        // SAFETY: the bytes live through the call, which reads `len` of them.
        did(|e| unsafe { ffi::g_key_file_load_from_data(file.0.as_ptr(), data.as_ptr().cast(), data.len(), flags, e) })?;
        Ok(file)
    }

    /// How many bytes it is, written out.
    pub fn size(&self) -> usize {
        let mut length = 0;
        // SAFETY: this file; the text given is ours, given back once.
        unsafe { ffi::g_free(ffi::g_key_file_to_data(self.0.as_ptr(), &mut length, null_mut()).cast()) };
        length
    }

    /// Every key with its group, in the file's order. A group whose name is
    /// no text cannot be asked for by it: an error, not a group left out.
    pub fn keys(&self) -> Result<Vec<(String, String)>, Error> {
        // SAFETY: this file, here and below; the lists given are ours.
        let groups = unsafe { texts(ffi::g_key_file_get_groups(self.0.as_ptr(), null_mut())) };
        let keys = |group: &str| {
            let group = name(group);
            call(|e| unsafe { ffi::g_key_file_get_keys(self.0.as_ptr(), group.as_ptr(), null_mut(), e) }).map(|k| unsafe { texts(k.as_ptr()) })
        };
        let mut all = Vec::new();
        for g in groups {
            all.extend(keys(&g)?.into_iter().map(|k| (g.clone(), k)));
        }
        Ok(all)
    }

    /// A key's value as it is written.
    pub fn value(&self, group: &str, key: &str) -> Result<String, Error> {
        let (group, key) = (name(group), name(key));
        let value = call(|e| unsafe { ffi::g_key_file_get_value(self.0.as_ptr(), group.as_ptr(), key.as_ptr(), e) })?;
        Ok(unsafe { taken(value.as_ptr()) }.unwrap_or_default())
    }

    /// A key's value as the text it is, its escapes read.
    pub fn text(&self, group: &str, key: &str) -> Result<String, Error> {
        let (group, key) = (name(group), name(key));
        let value = call(|e| unsafe { ffi::g_key_file_get_string(self.0.as_ptr(), group.as_ptr(), key.as_ptr(), e) })?;
        Ok(unsafe { taken(value.as_ptr()) }.unwrap_or_default())
    }

    /// A key's value as the list it is.
    pub fn list(&self, group: &str, key: &str) -> Result<Vec<String>, Error> {
        let (group, key) = (name(group), name(key));
        let list = call(|e| unsafe { ffi::g_key_file_get_string_list(self.0.as_ptr(), group.as_ptr(), key.as_ptr(), null_mut(), e) })?;
        Ok(unsafe { texts(list.as_ptr()) })
    }

    pub fn set_value(&self, group: &str, key: &str, value: &str) {
        let (group, key, value) = (name(group), name(key), name(value));
        unsafe { ffi::g_key_file_set_value(self.0.as_ptr(), group.as_ptr(), key.as_ptr(), value.as_ptr()) }
    }

    pub fn set_list(&self, group: &str, key: &str, values: &[String]) {
        let (group, key) = (name(group), name(key));
        let values: Vec<CString> = values.iter().map(|v| name(v)).collect();
        let list: Vec<*const c_char> = values.iter().map(|v| v.as_ptr()).collect();
        unsafe { ffi::g_key_file_set_string_list(self.0.as_ptr(), group.as_ptr(), key.as_ptr(), list.as_ptr(), list.len()) }
    }
}

/// The words that an app's package declares, of those that a person is asked
/// about, in the order of the image's list (patch 0014).
pub fn words_declared(metadata: &KeyFile) -> Result<Vec<String>, Error> {
    // SAFETY: the metadata is only read; the list is ours.
    let words = call(|e| unsafe { ffi::flatpak_get_words_declared(metadata.0.as_ptr(), e) })?;
    Ok(unsafe { texts(words.as_ptr()) })
}

/// What of the person's folders is asked about for an app's package, the
/// list that its start asks and gives (patch 0023). None: all of them, or
/// none, which `asks` tells apart. With `is_looked`, each that is not there for
/// this person, looked at as a start looks, says so.
pub fn folders_declared(metadata: &KeyFile, is_looked: bool) -> Result<Option<Vec<Folder>>, Error> {
    let mut missing = null_mut();
    let out = if is_looked { &mut missing as *mut _ } else { null_mut() };
    // SAFETY: the metadata is only read; the lists are ours.
    let words = call(|e| unsafe { ffi::flatpak_get_folders_declared(metadata.0.as_ptr(), out, e) })?;
    let words = unsafe { texts(words.as_ptr()) };
    let missing = NonNull::new(missing).map(|m| unsafe { texts(m.as_ptr()) }).unwrap_or_default();
    // A word that is no folder is all of them: then there is no list.
    let folders: Option<Vec<Folder>> = words
        .iter()
        .map(|word| {
            let (name, is_write) = folder::parse(word)?;
            let level = if is_write { FolderLevel::Write } else { FolderLevel::Read };
            Some(Folder { name: name.into(), level, missing: missing.contains(word).then_some(true) })
        })
        .collect();
    Ok(folders.filter(|all| !all.is_empty()))
}

/// What an app gets on this computer and what it asks for and does not get,
/// from its metadata and the words that the person said yes to, as a start
/// works it out. Reads files only.
pub fn permissions_here(id: &str, metadata: &KeyFile, allowed: &[String]) -> Result<(KeyFile, KeyFile), Error> {
    // When this computer's rules cannot be read the library gives the app
    // nothing, says so on the standard error, and calls that a success. Here
    // it is a failure: whatever it prints during this call, the answer is not
    // one to pass on as what the app is refused.
    thread_local!(static HEARD: RefCell<Option<String>> = const { RefCell::new(None) });
    extern "C" fn hear(words: *const c_char) {
        // SAFETY: a text of the library's, through this call.
        let words = unsafe { text(words) }.unwrap_or_default();
        if !HEARD.with_borrow_mut(|heard| heard.as_mut().map(|h| h.push_str(&words)).is_some()) {
            _ = std::io::Write::write_all(&mut std::io::stderr(), words.as_bytes());
        }
    }
    static LISTEN: Once = Once::new();
    // SAFETY: a function of the kind GLib calls, on the thread that prints.
    LISTEN.call_once(|| {
        let _ = unsafe { ffi::g_set_printerr_handler(Some(hear)) };
    });

    let id = name(id);
    let allowed: Vec<CString> = allowed.iter().map(|word| name(word)).collect();
    let allowed: Vec<*const c_char> = allowed.iter().map(|word| word.as_ptr()).chain([null()]).collect();
    let (mut gets, mut refused) = (null_mut(), null_mut());
    HEARD.set(Some(String::new()));
    // SAFETY: the metadata and the list, which ends with a null, are only
    // read; the two files it makes are ours.
    let done = did(|e| unsafe { ffi::flatpak_get_permissions_with(id.as_ptr(), metadata.0.as_ptr(), allowed.as_ptr(), &mut gets, &mut refused, e) });
    let heard = HEARD.take().unwrap_or_default();
    let made = (NonNull::new(gets).map(KeyFile), NonNull::new(refused).map(KeyFile));
    done?;
    match made {
        (Some(gets), Some(refused)) if heard.is_empty() => Ok((gets, refused)),
        _ => Err(Error { domain: "printed".into(), code: 0, message: heard.trim().into() }),
    }
}
