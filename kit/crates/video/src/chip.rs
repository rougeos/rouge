//! Pictures of a video chip's: dmabufs, which go to the surface as they are. GStreamer's two libraries
//! that know of them are loaded when the first such picture could come.

use std::ffi::CStr;
use std::sync::OnceLock;

use kit_core::surface::{Alpha, DmabufPlane, Form, Frame, FrameHandle, Layer, SurfaceHold};

use crate::form;
use crate::gst::{Gst, Ptr};

/// What the sink of such pictures takes.
pub const CAPS: &CStr = c"video/x-raw(memory:DMABuf),format=DMA_DRM";

/// How many buffers the decoder is asked to have over those it needs itself: the one on the screen, the one
/// that the graphics card copies, the one that waits for its time and the one that is made.
const SPARE: u32 = 4;

/// `GstVideoMeta`, as far as its strides.
#[repr(C)]
pub struct VideoMeta {
    meta_flags: u32,
    info: Ptr,
    buffer: Ptr,
    flags: u32,
    format: u32,
    id: i32,
    width: u32,
    height: u32,
    n_planes: u32,
    offset: [usize; 4],
    stride: [i32; 4],
}

macro_rules! functions {
    ($($library:literal $name:ident($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        pub struct Chip { $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }

        fn load() -> Option<Chip> {
            Some(Chip { $($name: {
                // SAFETY: names that end in a zero; the library stays.
                let symbol = unsafe {
                    let library = libc::dlopen(concat!($library, "\0").as_ptr().cast(), libc::RTLD_NOW | libc::RTLD_LOCAL);
                    if library.is_null() {
                        return None;
                    }
                    libc::dlsym(library, concat!(stringify!($name), "\0").as_ptr().cast())
                };
                if symbol.is_null() {
                    return None;
                }
                // SAFETY: the function of this name has this signature (GStreamer 1.x).
                unsafe { std::mem::transmute::<Ptr, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(symbol) }
            },)* })
        }
    };
}

functions! {
    "libgstvideo-1.0.so.0" gst_video_meta_api_get_type() -> usize;
    "libgstallocators-1.0.so.0" gst_is_dmabuf_memory(Ptr) -> i32;
    "libgstallocators-1.0.so.0" gst_dmabuf_memory_get_fd(Ptr) -> i32;
}

pub fn get() -> Option<&'static Chip> {
    static CHIP: OnceLock<Option<Chip>> = OnceLock::new();
    CHIP.get_or_init(load).as_ref()
}

/// The sink's `propose_allocation`: that the planes' places may be told with each buffer, and that buffers
/// are kept back here.
pub unsafe fn propose(gst: &Gst, chip: &Chip, query: Ptr) {
    // SAFETY: the query of the sink that asks.
    unsafe {
        (gst.gst_query_add_allocation_meta)(query, (chip.gst_video_meta_api_get_type)(), std::ptr::null_mut());
        (gst.gst_query_add_allocation_pool)(query, std::ptr::null_mut(), 0, SPARE, 0);
    }
}

/// A sample, held: its buffer is the decoder's again when this is dropped.
struct Sample {
    gst: &'static Gst,
    sample: Ptr,
}

// SAFETY: a reference may be given back from any thread.
unsafe impl Send for Sample {}

impl Drop for Sample {
    fn drop(&mut self) {
        // SAFETY: the reference that was handed to us.
        unsafe { (self.gst.gst_mini_object_unref)(self.sample) };
    }
}

/// A dmabuf picture as its sample says it.
struct Picture {
    fourcc: u32,
    modifier: u64,
    width: u32,
    height: u32,
    planes: Vec<DmabufPlane>,
}

/// Where each plane is: in which of the buffer's memories, and where in that memory's file.
unsafe fn picture(gst: &Gst, chip: &Chip, sample: Ptr) -> Option<Picture> {
    // SAFETY: a sample that the caller holds, and what it holds.
    unsafe {
        let buffer = (gst.gst_sample_get_buffer)(sample);
        let structure = (gst.gst_caps_get_structure)((gst.gst_sample_get_caps)(sample), 0);
        let (fourcc, modifier) = form::drm_format(&gst.string(structure, c"drm-format")?)?;
        let meta = (gst.gst_buffer_get_meta)(buffer, (chip.gst_video_meta_api_get_type)()).cast::<VideoMeta>().as_ref()?;
        let mut planes = Vec::new();
        for i in 0..(meta.n_planes as usize).min(4) {
            let (mut index, mut length, mut skip) = (0u32, 0u32, 0usize);
            if (gst.gst_buffer_find_memory)(buffer, meta.offset[i], 1, &mut index, &mut length, &mut skip) == 0 {
                return None;
            }
            let memory = (gst.gst_buffer_peek_memory)(buffer, index);
            if (chip.gst_is_dmabuf_memory)(memory) == 0 {
                return None;
            }
            let (mut start, mut most) = (0usize, 0usize);
            (gst.gst_memory_get_sizes)(memory, &mut start, &mut most);
            let offset = u32::try_from(start + skip).ok()?;
            planes.push(DmabufPlane { fd: (chip.gst_dmabuf_memory_get_fd)(memory), offset, stride: u32::try_from(meta.stride[i]).ok()? });
        }
        let number = |name: &CStr| {
            let mut value = 0;
            (gst.gst_structure_get_int)(structure, name.as_ptr(), &mut value);
            u32::try_from(value).ok().filter(|v| *v > 0)
        };
        let (width, height) = (number(c"width")?, number(c"height")?);
        (!planes.is_empty()).then_some(Picture { fourcc, modifier, width, height, planes })
    }
}

/// Hands the sample's picture to the surface with the sample itself, and says its size. `None`, with the
/// sample given back, when it is no dmabuf picture that can be told.
///
/// # Safety
/// `sample` is a sample whose reference is handed over.
pub unsafe fn show(gst: &'static Gst, chip: &Chip, sample: Ptr, hold: &dyn SurfaceHold, form: impl FnOnce(u32) -> Form) -> Option<(u32, u32)> {
    let held = Sample { gst, sample };
    // SAFETY: held until the lending below is over.
    let picture = unsafe { picture(gst, chip, sample) }?;
    let Picture { fourcc, modifier, width, height, ref planes } = picture;
    let form = form(height);
    let handle = FrameHandle::Dmabuf { fourcc, modifier, planes };
    hold.present(Layer::Main, Frame { handle, width, height, alpha: Alpha::Opaque, form }, Some(Box::new(held)));
    Some(form.seen(width, height))
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd};
    use std::ffi::c_char;
    use std::sync::Mutex;

    use kit_core::surface::{Caret, Cursor, Lent};

    use super::*;

    const NV12: u32 = 23;

    /// A picture as the surface got it: its format, each plane's file and place, and what it was lent with.
    struct Got {
        format: (u32, u64),
        planes: Vec<(u64, u32, u32)>,
        lent: Option<Lent>,
    }

    /// Keeps what it is lent.
    #[derive(Default)]
    struct Keeps(Mutex<Vec<Got>>);

    fn file_of(fd: i32) -> u64 {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(format!("/proc/self/fd/{fd}")).unwrap().ino()
    }

    impl SurfaceHold for Keeps {
        fn present(&self, _layer: Layer, frame: Frame<'_>, lent: Option<Lent>) {
            let FrameHandle::Dmabuf { fourcc, modifier, planes } = frame.handle else { panic!("not a dmabuf") };
            let planes = planes.iter().map(|p| (file_of(p.fd), p.offset, p.stride)).collect();
            self.0.lock().unwrap().push(Got { format: (fourcc, modifier), planes, lent });
        }
        fn popup(&self, _rect: Option<[f32; 4]>) {}
        fn cursor(&self, _cursor: Cursor) {}
        fn focus_next(&self, _forward: bool) {}
        fn caret(&self, _caret: Option<Caret>) {}
        fn clear(&self) {}
        fn stop(&self) {}
        fn end(&self) {}
    }

    fn memory(bytes: u64) -> File {
        // SAFETY: a new anonymous file, ours.
        let file = unsafe { File::from_raw_fd(libc::memfd_create(c"kit-chip".as_ptr(), libc::MFD_CLOEXEC)) };
        file.set_len(bytes).unwrap();
        file
    }

    /// How many of the files of these numbers are open.
    fn open_of(inodes: &[u64]) -> usize {
        use std::os::unix::fs::MetadataExt;
        let files = std::fs::read_dir("/proc/self/fd").unwrap().filter_map(|f| std::fs::metadata(f.ok()?.path()).ok());
        files.filter(|file| inodes.contains(&file.ino())).count()
    }

    fn symbol<F: Copy>(library: &CStr, name: &CStr) -> F {
        // SAFETY: a function of the name, whose type the caller says.
        unsafe {
            let library = libc::dlopen(library.as_ptr(), libc::RTLD_NOW);
            let symbol = libc::dlsym(library, name.as_ptr());
            assert!(!symbol.is_null(), "no {name:?}");
            std::mem::transmute_copy(&symbol)
        }
    }

    /// A sample as a decoder on a chip hands it over: 64 by 32, in as many memories as `files`.
    unsafe fn sample(gst: &Gst, files: Vec<File>, offsets: [usize; 2]) -> Ptr {
        const ALLOCATORS: &CStr = c"libgstallocators-1.0.so.0";
        let new_allocator: unsafe extern "C" fn() -> Ptr = symbol(ALLOCATORS, c"gst_dmabuf_allocator_new");
        let allocate: unsafe extern "C" fn(Ptr, i32, usize) -> Ptr = symbol(ALLOCATORS, c"gst_dmabuf_allocator_alloc");
        let core = c"libgstreamer-1.0.so.0";
        let new_buffer: unsafe extern "C" fn() -> Ptr = symbol(core, c"gst_buffer_new");
        let append: unsafe extern "C" fn(Ptr, Ptr) = symbol(core, c"gst_buffer_append_memory");
        let caps_of: unsafe extern "C" fn(*const c_char) -> Ptr = symbol(core, c"gst_caps_from_string");
        let new_sample: unsafe extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> Ptr = symbol(core, c"gst_sample_new");
        type AddMeta = unsafe extern "C" fn(Ptr, u32, u32, u32, u32, u32, *const usize, *const i32) -> Ptr;
        let add_meta: AddMeta = symbol(c"libgstvideo-1.0.so.0", c"gst_buffer_add_video_meta_full");
        // SAFETY: GStreamer is started; each object is handed to the next, which owns it.
        unsafe {
            let allocator = new_allocator();
            let buffer = new_buffer();
            for file in files {
                let size = file.metadata().unwrap().len() as usize;
                append(buffer, allocate(allocator, file.into_raw_fd(), size));
            }
            let strides = [64, 64];
            add_meta(buffer, 0, NV12, 64, 32, 2, offsets.as_ptr(), strides.as_ptr());
            let caps = caps_of(c"video/x-raw(memory:DMABuf),format=DMA_DRM,drm-format=NV12:0x0100000000000002,width=64,height=32".as_ptr());
            let sample = new_sample(buffer, caps, std::ptr::null_mut(), std::ptr::null_mut());
            (gst.gst_mini_object_unref)(buffer);
            (gst.gst_mini_object_unref)(caps);
            (gst.gst_object_unref)(allocator);
            sample
        }
    }

    /// Without a video chip: samples made here go the way of a chip's.
    #[test]
    fn a_dmabuf_picture_is_lent_with_its_planes_until_it_is_given_back() {
        let gst = crate::gst::get().expect("GStreamer");
        let chip = get().expect("GStreamer's video and allocator libraries");
        let form = |height| Form { color: form::color(None, height), ..Form::default() };
        // One memory with both planes, then one for each.
        for (files, offsets, places) in [
            (vec![memory(64 * 48)], [0, 64 * 32], [(0, 0), (0, 64 * 32)]),
            (vec![memory(64 * 32), memory(64 * 16)], [0, 64 * 32], [(0, 0), (1, 0)]),
        ] {
            let inodes: Vec<u64> = files.iter().map(|f| file_of(f.as_raw_fd())).collect();
            let count = files.len();
            let hold = Keeps::default();
            // SAFETY: a sample made for this.
            let seen = unsafe { show(gst, chip, sample(gst, files, offsets), &hold, form) };
            assert_eq!(seen, Some((64, 32)));
            let mut kept = hold.0.lock().unwrap();
            let Got { format, planes, lent } = kept.pop().expect("a picture");
            assert_eq!(format, (0x3231_564e, 0x0100_0000_0000_0002));
            let want: Vec<_> = places.iter().map(|&(i, offset)| (inodes[i], offset, 64)).collect();
            assert_eq!(planes, want);
            assert_eq!(open_of(&inodes), count, "lent: the buffer is still there");
            drop(lent);
            assert_eq!(open_of(&inodes), 0, "given back: the sample and its buffer are let go");
        }
    }
}
