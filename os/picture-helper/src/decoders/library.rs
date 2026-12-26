//! Every picture that is not an ordinary JPEG, with the image's picture library (glycin). This
//! program is the library's calling side: it starts one of the library's loaders, which decodes
//! the file in a process of its own, and gets the pixels upright and in sRGB from it.
//!
//! The library's own sandbox is off here, since the helper's is around all of it. What it starts
//! is our `loader`, which puts the strict filter on before it becomes the library's.

// The library applies ICC profiles itself.
#[allow(dead_code)]
mod color;

use std::ffi::{c_char, c_int, c_void, CStr};
use std::fs;
use std::os::unix::fs::symlink;

use picture_helper::answer::Status;
use picture_helper::confine::Allow;
use picture_helper::inside::{done, fail, file, pixels, Job};
use picture_helper::kind::{svg_start, Kind};
use picture_helper::processors::ANSWERS;
use picture_helper::resample::{resample, Window};

#[repr(C)]
struct GError {
    domain: u32,
    code: c_int,
    message: *const c_char,
}

#[link(name = "glib-2.0")]
extern "C" {
    fn g_bytes_new_static(bytes: *const c_void, length: usize) -> *mut c_void;
    fn g_bytes_get_data(bytes: *mut c_void, length: *mut usize) -> *const u8;
}

// glycin.h, version 2.
#[link(name = "glycin-2")]
extern "C" {
    fn gly_loader_new_for_bytes(bytes: *mut c_void) -> *mut c_void;
    fn gly_loader_set_sandbox_selector(loader: *mut c_void, selector: c_int);
    fn gly_loader_set_accepted_memory_formats(loader: *mut c_void, formats: c_int);
    fn gly_loader_load(loader: *mut c_void, error: *mut *mut GError) -> *mut c_void;
    fn gly_image_get_width(image: *mut c_void) -> u32;
    fn gly_image_get_height(image: *mut c_void) -> u32;
    fn gly_frame_request_new() -> *mut c_void;
    fn gly_frame_request_set_scale(request: *mut c_void, width: u32, height: u32);
    fn gly_image_get_specific_frame(image: *mut c_void, request: *mut c_void, error: *mut *mut GError) -> *mut c_void;
    fn gly_frame_get_width(frame: *mut c_void) -> u32;
    fn gly_frame_get_height(frame: *mut c_void) -> u32;
    fn gly_frame_get_stride(frame: *mut c_void) -> u32;
    fn gly_frame_get_buf_bytes(frame: *mut c_void) -> *mut c_void;
    fn gly_frame_get_color_cicp(frame: *mut c_void) -> *const [u8; 4];
}
const NOT_SANDBOXED: c_int = 3;
/// Red, green, blue and alpha, a byte each, the alpha straight.
const ONLY_RGBA_8: c_int = 1 << 5;

/// Where this program tells the library which loader there is.
const DATA: &str = "/tmp/picture";

fn main() {
    let job = Job::begin(Allow::Processes);
    if let Err(e) = one_loader(&job) {
        fail(Status::Failed, &format!("{DATA}: {e}"));
    }
    std::env::set_var("GLYCIN_DATA_DIR", DATA);
    let mut file = file();
    if job.kind == Kind::Svg {
        file = from_root(file);
    }
    unsafe {
        let mut error = std::ptr::null_mut();
        let loader = gly_loader_new_for_bytes(g_bytes_new_static(file.as_ptr().cast(), file.len()));
        gly_loader_set_sandbox_selector(loader, NOT_SANDBOXED);
        gly_loader_set_accepted_memory_formats(loader, ONLY_RGBA_8);
        let image = quiet(|| gly_loader_load(loader, &mut error));
        if image.is_null() {
            refused(error, 0);
        }
        let (w, h) = (gly_image_get_width(image), gly_image_get_height(image));
        let original = (w as f64, h as f64);
        let plan = job.plan(original.0, original.1, 1);

        let request = gly_frame_request_new();
        if job.kind.is_vector() {
            gly_frame_request_set_scale(request, plan.drawn.0, plan.drawn.1);
        }
        let frame = gly_image_get_specific_frame(image, request, &mut error);
        if frame.is_null() {
            refused(error, w as u64 * h as u64);
        }
        let (fw, fh) = (gly_frame_get_width(frame), gly_frame_get_height(frame));
        let stride = gly_frame_get_stride(frame) as usize;
        let mut length = 0;
        let data = g_bytes_get_data(gly_frame_get_buf_bytes(frame), &mut length);
        if data.is_null() || fw == 0 || fh == 0 || stride < fw as usize * 4 || length / stride < fh as usize {
            fail(Status::Failed, &format!("a frame of {fw} by {fh} in {length} bytes"));
        }
        let place = pixels(plan.out);
        let window = Window::center((fw, fh), plan.shown);
        resample(std::slice::from_raw_parts(data, length), stride, (fw, fh), window, place, plan.out);
        // The library applies an ICC profile itself, and leaves these numbers to its caller.
        if let Some([primaries, transfer, ..]) = gly_frame_get_color_cicp(frame).as_ref() {
            color::from_numbers(*primaries, *transfer, place);
        }
        done(plan, original, 1);
    }
}

/// The library warns that its own sandbox is off. In a log that would read as if there were none.
fn quiet<T>(call: impl FnOnce() -> T) -> T {
    unsafe {
        let errors = libc::fcntl(2, libc::F_DUPFD_CLOEXEC, 3);
        let nothing = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
        libc::dup2(nothing, 2);
        let result = call();
        libc::dup2(errors, 2);
        result
    }
}

/// Tells the library of one loader, ours, for this one kind. A file it takes for another kind has
/// no loader then.
fn one_loader(job: &Job) -> std::io::Result<()> {
    let name = match job.kind {
        Kind::Avif => "glycin-heif",
        Kind::Jxl => "glycin-jxl",
        Kind::Svg => "glycin-svg",
        _ => "glycin-image-rs",
    };
    let folder = format!("{DATA}/glycin-loaders/2+/conf.d");
    fs::create_dir_all(&folder)?;
    for (ours, there) in [("loader", name), (ANSWERS, ANSWERS)] {
        symlink(format!("{}/{ours}", job.folder), format!("{DATA}/{there}"))?;
    }
    let mut text = format!("[loader:{}]\nExec={DATA}/{name}\n", job.kind.mime());
    if job.kind == Kind::Png {
        text += &format!("[loader:image/apng]\nExec={DATA}/{name}\n");
    }
    fs::write(format!("{folder}/picture.conf"), text)
}

/// The library knows an SVG by `<svg` in its first bytes only. When a long comment comes first,
/// it gets the file from there on, if nothing before it changes what the rest means.
fn from_root(file: &'static [u8]) -> &'static [u8] {
    let start = svg_start(file).unwrap_or(0);
    let before = String::from_utf8_lossy(&file[..start]).to_lowercase();
    let matters = before.contains("<!doctype") || before.contains("encoding") && !before.contains("utf-8");
    if matters { file } else { &file[start..] }
}

/// The library's error. Its loader's end says nothing about the file, but a large picture most
/// likely took more memory than there is.
unsafe fn refused(error: *const GError, pixels: u64) -> ! {
    let why = match error.as_ref() {
        Some(e) => CStr::from_ptr(e.message).to_string_lossy().into_owned(),
        None => String::new(),
    };
    let status = match why.contains("exited early") {
        true if pixels * 8 > 1 << 30 => Status::TooLarge,
        true => Status::Failed,
        false => Status::Damaged,
    };
    fail(status, &why)
}
