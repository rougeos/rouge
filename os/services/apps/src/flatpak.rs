//! The calls of Flatpak's library that the service makes, and nothing else
//! of it. Declared here by hand: the published bindings (`libflatpak`, MIT)
//! bring some forty crates for these thirty functions, and know none that
//! our own patches add. Every `unsafe` of the service but the kernel's is in
//! this file. No call is given a cancellable: see worker.rs.
//! The declarations are Flatpak 1.18.6's (`common/flatpak-*.h`).

use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut, NonNull};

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

    #[link(name = "glib-2.0")]
    extern "C" {
        pub fn g_error_free(e: *mut GError);
        pub fn g_free(p: *mut c_void);
        pub fn g_quark_to_string(q: u32) -> Text;
        pub fn g_ptr_array_unref(a: *mut GPtrArray);
        pub fn g_bytes_get_data(b: *mut c_void, size: *mut usize) -> *const c_void;
    }
    #[link(name = "gobject-2.0")]
    extern "C" {
        pub fn g_object_ref(o: Object) -> Object;
        pub fn g_object_unref(o: Object);
    }
    #[link(name = "gio-2.0")]
    extern "C" {
        pub fn g_file_new_for_path(path: Text) -> Object;
        pub fn g_file_get_path(f: Object) -> *mut c_char;
    }
    #[link(name = "flatpak")]
    extern "C" {
        pub fn flatpak_get_default_arch() -> Text;
        pub fn flatpak_get_system_installations(c: Object, e: Failure) -> *mut GPtrArray;
        pub fn flatpak_installation_new_for_path(path: Object, is_user: c_int, c: Object, e: Failure) -> Object;
        pub fn flatpak_installation_list_installed_refs(i: Object, c: Object, e: Failure) -> *mut GPtrArray;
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
        pub fn flatpak_remote_ref_get_installed_size(r: Object) -> u64;
        pub fn flatpak_remote_ref_get_download_size(r: Object) -> u64;
        pub fn flatpak_remote_ref_get_metadata(r: Object) -> *mut c_void;
        pub fn flatpak_related_ref_should_download(r: Object) -> c_int;
        pub fn flatpak_related_ref_get_subpaths(r: Object) -> *const Text;
        pub fn flatpak_instance_get_all() -> *mut GPtrArray;
        pub fn flatpak_instance_get_app(i: Object) -> Text;
        pub fn flatpak_instance_is_running(i: Object) -> c_int;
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

/// A GObject we hold one reference to.
struct Object(NonNull<c_void>);

// SAFETY: GObject's reference count is atomic, and the objects here are read
// only after they are made (an installation is documented as thread-safe).
unsafe impl Send for Object {}
unsafe impl Sync for Object {}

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
    /// Reads `kind/id/arch/branch`, or, for a runtime as an app names it,
    /// `id/arch/branch`.
    pub fn parse(s: &str) -> Option<Piece> {
        let p: Vec<&str> = s.split('/').collect();
        let (kind, rest) = match p.as_slice() {
            ["app", rest @ ..] if rest.len() == 3 => (Kind::App, rest),
            ["runtime", rest @ ..] if rest.len() == 3 => (Kind::Runtime, rest),
            rest if rest.len() == 3 => (Kind::Runtime, rest),
            _ => return None,
        };
        (!rest.iter().any(|x| x.is_empty())).then(|| Piece { kind, id: rest[0].into(), arch: rest[1].into(), branch: rest[2].into() })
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

/// An installed app or runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub piece: Piece,
    pub commit: String,
    pub source: String,
    /// The sizes of its files, added up when it was installed.
    pub disk: u64,
    /// Of an app's installed branches, the one that runs.
    pub is_current: bool,
    pub name: Option<String>,
    pub version: Option<String>,
}

/// An app or runtime that a source offers.
pub struct Offered {
    pub piece: Piece,
    pub commit: String,
    object: Object,
}

impl Offered {
    pub fn download(&self) -> u64 {
        // SAFETY: a live FlatpakRemoteRef, here and below.
        unsafe { ffi::flatpak_remote_ref_get_download_size(self.object.ptr()) }
    }

    pub fn disk(&self) -> u64 {
        unsafe { ffi::flatpak_remote_ref_get_installed_size(self.object.ptr()) }
    }

    /// The app's own file of what it is and asks for.
    pub fn metadata(&self) -> String {
        let mut size = 0usize;
        // SAFETY: the GBytes belongs to the ref, which outlives this read.
        let bytes = unsafe {
            let b = ffi::flatpak_remote_ref_get_metadata(self.object.ptr());
            if b.is_null() {
                return String::new();
            }
            let data = ffi::g_bytes_get_data(b, &mut size);
            if data.is_null() || size == 0 {
                return String::new();
            }
            std::slice::from_raw_parts(data.cast::<u8>(), size)
        };
        String::from_utf8_lossy(bytes).into_owned()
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

/// This machine's kind, in Flatpak's words.
pub fn arch() -> String {
    // SAFETY: a text that lives as long as the process.
    unsafe { text(ffi::flatpak_get_default_arch()) }.unwrap_or_default()
}

/// The ids of the apps that are open.
pub fn running() -> Vec<String> {
    // SAFETY: an array of FlatpakInstance that is ours; their texts are
    // their own.
    let Some(all) = NonNull::new(unsafe { ffi::flatpak_instance_get_all() }) else { return Vec::new() };
    let is_open = |i: &Object| unsafe { ffi::flatpak_instance_is_running(i.ptr()) != 0 };
    objects(all).iter().filter(|i| is_open(i)).filter_map(|i| unsafe { text(ffi::flatpak_instance_get_app(i.ptr())) }).collect()
}

/// One place where apps are installed.
pub struct Installation(Object);

impl Installation {
    /// The one at a path, as a person's own. Made anew for each call: it
    /// keeps what it read of its sources.
    pub fn at(path: &Path) -> Result<Installation, Error> {
        let path = name(&path.to_string_lossy());
        // SAFETY: never null; the reference is ours.
        let file = Object(NonNull::new(unsafe { ffi::g_file_new_for_path(path.as_ptr()) }).expect("a file"));
        call(|e| unsafe { ffi::flatpak_installation_new_for_path(file.ptr(), 1, null_mut(), e) }).map(|i| Installation(Object(i)))
    }

    /// The image's.
    pub fn of_image() -> Result<Vec<Installation>, Error> {
        let all = call(|e| unsafe { ffi::flatpak_get_system_installations(null_mut(), e) })?;
        Ok(objects(all).into_iter().map(Installation).collect())
    }

    pub fn installed(&self) -> Result<Vec<Installed>, Error> {
        let all = call(|e| unsafe { ffi::flatpak_installation_list_installed_refs(self.0.ptr(), null_mut(), e) })?;
        Ok(objects(all)
            .iter()
            .map(|o| {
                // SAFETY: a live FlatpakInstalledRef; its texts are its own.
                unsafe {
                    Installed {
                        piece: Piece::of(o),
                        commit: text(ffi::flatpak_ref_get_commit(o.ptr())).unwrap_or_default(),
                        source: text(ffi::flatpak_installed_ref_get_origin(o.ptr())).unwrap_or_default(),
                        disk: ffi::flatpak_installed_ref_get_installed_size(o.ptr()),
                        is_current: ffi::flatpak_installed_ref_get_is_current(o.ptr()) != 0,
                        name: text(ffi::flatpak_installed_ref_get_appdata_name(o.ptr())),
                        version: text(ffi::flatpak_installed_ref_get_appdata_version(o.ptr())),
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
                        default_branch: taken(ffi::flatpak_remote_get_default_branch(o.ptr())),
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
        // The call gives a yes or no: a stand-in for "something" keeps one
        // way of reading errors.
        let mut yes = 0u8;
        call(|e| unsafe {
            let done = ffi::flatpak_installation_update_appstream_full_sync(
                self.0.ptr(),
                source.as_ptr(),
                null(),
                Some(progress::<F>),
                (&mut on_progress as *mut F).cast(),
                &mut changed,
                null_mut(),
                e,
            );
            if done != 0 { &mut yes as *mut u8 } else { null_mut() }
        })?;
        Ok(changed != 0)
    }
}
