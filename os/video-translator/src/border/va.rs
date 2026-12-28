//! libva's side: the calls that a player makes, with its pointers. Each pointer is checked and
//! read or written here, once; what the call means is in `driver`.
//!
//! The rules that make this sound are VA-API's own: a pointer that is not null points to as many
//! values as the call says, and stays valid during the call.
use super::plain::{Readable, Shared};
use super::va_abi::*;
use crate::decoder::Part;
use crate::driver::{Buffer, Driver, Image, Status};
use crate::formats::LONGEST_SIDE;
use crate::say::say;
use std::collections::BTreeMap;
use std::ffi::{c_int, c_void};
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;
use std::time::Duration;

type Context = *mut DriverContext;
type Answer<T> = Result<T, Status>;

/// What a display of the player's holds.
struct Loaded {
    driver: Driver,
    /// Files given out for buffers (`vaAcquireBufferHandle`), until the player releases them.
    lent: Mutex<BTreeMap<u32, OwnedFd>>,
}

/// Runs a call. A panic ends here: it must not reach the player, which is not ours to unwind.
///
/// # Safety
/// `context` is libva's, and `init` filled it.
#[track_caller]
unsafe fn call(context: Context, work: impl FnOnce(&Loaded) -> Answer<()>) -> i32 {
    // SAFETY: the caller's promise; `data` is set in `init` and cleared in `terminate`, after
    // which libva makes no more calls.
    let loaded = unsafe { context.as_ref().and_then(|it| it.data.cast::<Loaded>().as_ref()) };
    let Some(loaded) = loaded else {
        return Status::OperationFailed as i32;
    };
    match catch_unwind(AssertUnwindSafe(|| work(loaded))) {
        Ok(Ok(())) => 0,
        Ok(Err(status)) => {
            let line = std::panic::Location::caller().line();
            say(format_args!(
                "the call at line {line} is answered with {status:?}"
            ));
            status as i32
        }
        Err(_) => Status::OperationFailed as i32,
    }
}

/// # Safety
/// `at` is null or has room for one value.
unsafe fn give<T>(at: *mut T, value: T) -> Answer<()> {
    if at.is_null() {
        return Err(Status::InvalidParameter);
    }
    // SAFETY: the caller's promise; the old value is a number and needs no drop.
    unsafe { at.write_unaligned(value) };
    Ok(())
}

/// # Safety
/// `at` is null or has room for as many values.
unsafe fn give_all<T: Copy>(at: *mut T, values: &[T]) -> Answer<()> {
    if values.is_empty() {
        return Ok(());
    }
    if at.is_null() {
        return Err(Status::InvalidParameter);
    }
    // SAFETY: the caller's promise; our own memory cannot overlap the player's.
    unsafe {
        let size = std::mem::size_of_val(values);
        std::ptr::copy_nonoverlapping(values.as_ptr().cast::<u8>(), at.cast::<u8>(), size);
    }
    Ok(())
}

/// One field of a player's structure, and no other. A player fills in what a call reads and may
/// leave the rest as its memory was, so a structure is never read whole.
macro_rules! field {
    ($at:expr, $name:ident) => {
        std::ptr::addr_of!((*$at).$name).read_unaligned()
    };
}

/// Where each of a player's structures lies.
///
/// # Safety
/// `at` is null or points to `count` structures.
unsafe fn each<T>(at: *mut T, count: usize) -> Answer<impl Iterator<Item = *mut T>> {
    if count > 4096 || count > 0 && at.is_null() {
        return Err(Status::InvalidParameter);
    }
    // SAFETY: the caller's promise.
    Ok((0..count).map(move |it| unsafe { at.add(it) }))
}

/// The numbers in a player's list.
///
/// # Safety
/// `at` is null or has `count` values, all of them written.
unsafe fn take<T: Readable>(at: *const T, count: usize) -> Answer<Vec<T>> {
    if count == 0 {
        return Ok(Vec::new());
    }
    if at.is_null() || count > 4096 {
        return Err(Status::InvalidParameter);
    }
    // SAFETY: the caller's promise.
    Ok((0..count)
        .map(|it| unsafe { at.add(it).read_unaligned() })
        .collect())
}

fn count(number: c_int) -> Answer<usize> {
    usize::try_from(number).map_err(|_| Status::InvalidParameter)
}

fn side(number: c_int) -> Answer<u32> {
    u32::try_from(number).map_err(|_| Status::InvalidParameter)
}

fn rt_formats(depths: &[u8]) -> u32 {
    depths.iter().fold(0, |all, depth| {
        all | if *depth > 8 { RT_YUV420_10 } else { RT_YUV420 }
    })
}

fn fourcc_of(depth: u8) -> u32 {
    u32::from_le_bytes(*if depth > 8 { b"P010" } else { b"NV12" })
}

fn depth_of(fourcc: u32) -> Option<u8> {
    [8, 10].into_iter().find(|it| fourcc_of(*it) == fourcc)
}

fn attribute(kind: u32, offered: u32) -> u32 {
    match kind {
        CONFIG_RT_FORMAT => offered,
        CONFIG_SLICE_MODE => SLICE_MODE_NORMAL,
        CONFIG_MOST_WIDTH | CONFIG_MOST_HEIGHT => LONGEST_SIDE,
        _ => ATTRIBUTE_NOT_SUPPORTED,
    }
}

unsafe extern "C" fn terminate(context: Context) -> i32 {
    // SAFETY: libva's context; `data` came from `Box::into_raw` and is taken once.
    unsafe {
        let Some(context) = context.as_mut() else { return 0 };
        let data = std::mem::replace(&mut context.data, std::ptr::null_mut());
        if !data.is_null() {
            let loaded = Box::from_raw(data.cast::<Loaded>());
            let _ = catch_unwind(AssertUnwindSafe(|| drop(loaded)));
        }
    }
    0
}

unsafe extern "C" fn query_config_profiles(context: Context, list: *mut i32, size: *mut c_int) -> i32 {
    // SAFETY: the player has room for `max_profiles`, which `init` set to more than we have.
    unsafe {
        call(context, |it| {
            let profiles = it.driver.profiles();
            give_all(list, &profiles)?;
            give(size, profiles.len() as c_int)
        })
    }
}

unsafe extern "C" fn query_config_entrypoints(
    context: Context,
    profile: i32,
    list: *mut i32,
    size: *mut c_int,
) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            it.driver.depths(profile)?;
            give(list, ENTRYPOINT_DECODE)?;
            give(size, 1)
        })
    }
}

unsafe extern "C" fn get_config_attributes(
    context: Context,
    profile: i32,
    entrypoint: i32,
    list: *mut ConfigAttribute,
    size: c_int,
) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            let offered = rt_formats(&it.driver.depths(profile)?);
            if entrypoint != ENTRYPOINT_DECODE {
                return Err(Status::UnsupportedEntrypoint);
            }
            for at in each(list, count(size)?)? {
                let value = attribute(field!(at, kind), offered);
                std::ptr::addr_of_mut!((*at).value).write_unaligned(value);
            }
            Ok(())
        })
    }
}

unsafe extern "C" fn create_config(
    context: Context,
    profile: i32,
    entrypoint: i32,
    list: *mut ConfigAttribute,
    size: c_int,
    config: *mut u32,
) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            it.driver.depths(profile)?;
            if entrypoint != ENTRYPOINT_DECODE {
                return Err(Status::UnsupportedEntrypoint);
            }
            // Empty: the player leaves it to us.
            let mut depths = Vec::new();
            for at in each(list, count(size)?)? {
                match field!(at, kind) {
                    CONFIG_RT_FORMAT => {
                        let asked = field!(at, value);
                        depths = [8, 10]
                            .into_iter()
                            .filter(|it| asked & rt_formats(&[*it]) != 0)
                            .collect();
                        if depths.is_empty() {
                            return Err(Status::UnsupportedFormat);
                        }
                    }
                    CONFIG_SLICE_MODE if field!(at, value) & SLICE_MODE_NORMAL == 0 => {
                        return Err(Status::AttributeNotSupported);
                    }
                    _ => {}
                }
            }
            if config.is_null() {
                return Err(Status::InvalidParameter);
            }
            give(config, it.driver.create_config(profile, &depths)?)
        })
    }
}

unsafe extern "C" fn destroy_config(context: Context, config: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe { call(context, |it| it.driver.destroy_config(config)) }
}

unsafe extern "C" fn query_config_attributes(
    context: Context,
    config: u32,
    profile: *mut i32,
    entrypoint: *mut i32,
    list: *mut ConfigAttribute,
    size: *mut c_int,
) -> i32 {
    // SAFETY: the player has room for `max_attributes`, which `init` set to more than these.
    unsafe {
        call(context, |it| {
            let known = it.driver.config(config)?;
            let accepted = rt_formats(&known.depths);
            let kinds = [
                CONFIG_RT_FORMAT,
                CONFIG_SLICE_MODE,
                CONFIG_MOST_WIDTH,
                CONFIG_MOST_HEIGHT,
            ];
            let attributes = kinds.map(|kind| ConfigAttribute {
                kind,
                value: attribute(kind, accepted),
            });
            give(profile, known.profile)?;
            give(entrypoint, ENTRYPOINT_DECODE)?;
            give_all(list, &attributes)?;
            give(size, attributes.len() as c_int)
        })
    }
}

unsafe extern "C" fn create_surfaces(
    context: Context,
    width: c_int,
    height: c_int,
    format: c_int,
    size: c_int,
    surfaces: *mut u32,
) -> i32 {
    let (Ok(width), Ok(height), Ok(size)) = (side(width), side(height), side(size)) else {
        return Status::InvalidParameter as i32;
    };
    // SAFETY: the same call in its newer form, without attributes.
    unsafe {
        create_surfaces2(
            context,
            format as u32,
            width,
            height,
            surfaces,
            size,
            std::ptr::null_mut(),
            0,
        )
    }
}

unsafe extern "C" fn create_surfaces2(
    context: Context,
    format: u32,
    width: u32,
    height: u32,
    surfaces: *mut u32,
    size: u32,
    list: *mut SurfaceAttribute,
    attributes: u32,
) -> i32 {
    // SAFETY: as in the module's rules; for the modifiers, see there.
    unsafe {
        call(context, |it| {
            let mut depth = match format {
                RT_YUV420 => 8,
                RT_YUV420_10 => 10,
                _ => return Err(Status::UnsupportedFormat),
            };
            // Whatever their flags say: one that we cannot meet must not be passed over.
            for at in each(list, attributes as usize)? {
                // The union's number and its pointer start at the same byte.
                let value = std::ptr::addr_of!((*at).value);
                let number = || match field!(at, value_kind) {
                    VALUE_NUMBER => Ok(value.cast::<u32>().read_unaligned()),
                    _ => Err(Status::InvalidParameter),
                };
                let pointer = || match field!(at, value_kind) {
                    VALUE_POINTER => Ok(value.cast::<*const c_void>().read_unaligned()),
                    _ => Err(Status::InvalidParameter),
                };
                match field!(at, kind) {
                    SURFACE_PIXEL_FORMAT => {
                        depth = depth_of(number()?).ok_or(Status::UnsupportedFormat)?;
                    }
                    // The memory is the decoder's; a player that brings its own is told so.
                    SURFACE_MEMORY_TYPE if number()? & (MEMORY_VA | MEMORY_DRM_PRIME_2) == 0 => {
                        return Err(Status::UnsupportedMemory);
                    }
                    SURFACE_EXTERNAL_MEMORY if !pointer()?.is_null() => {
                        return Err(Status::UnsupportedMemory);
                    }
                    SURFACE_MODIFIERS => {
                        let list = pointer()?.cast::<ModifierList>();
                        // 0 is plain rows, the only way that these pictures lie.
                        if !list.is_null()
                            && !take(field!(list, modifiers), field!(list, count) as usize)?.contains(&0)
                        {
                            return Err(Status::AttributeNotSupported);
                        }
                    }
                    _ => {}
                }
            }
            if surfaces.is_null() || size > 4096 {
                return Err(Status::InvalidParameter);
            }
            give_all(
                surfaces,
                &it.driver.create_surfaces(width, height, depth, size as usize)?,
            )
        })
    }
}

unsafe extern "C" fn destroy_surfaces(context: Context, surfaces: *mut u32, size: c_int) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            it.driver.destroy_surfaces(&take(surfaces, count(size)?)?)
        })
    }
}

unsafe extern "C" fn query_surface_attributes(
    context: Context,
    config: u32,
    list: *mut SurfaceAttribute,
    size: *mut u32,
) -> i32 {
    // SAFETY: `size` holds how many the list has room for; without a list, only the number is asked.
    unsafe {
        call(context, |it| {
            let depths = it.driver.config(config)?.depths;
            let both = SURFACE_GETTABLE | SURFACE_SETTABLE;
            let mut attributes: Vec<_> = depths
                .iter()
                .map(|it| (SURFACE_PIXEL_FORMAT, both, fourcc_of(*it)))
                .collect();
            attributes.extend([
                (SURFACE_LEAST_WIDTH, SURFACE_GETTABLE, 1),
                (SURFACE_LEAST_HEIGHT, SURFACE_GETTABLE, 1),
                (SURFACE_MOST_WIDTH, SURFACE_GETTABLE, LONGEST_SIDE),
                (SURFACE_MOST_HEIGHT, SURFACE_GETTABLE, LONGEST_SIDE),
                (SURFACE_MEMORY_TYPE, both, MEMORY_VA | MEMORY_DRM_PRIME_2),
            ]);
            // Without a list the player only asks how many there are, and `size` says nothing yet.
            if list.is_null() {
                return give(size, attributes.len() as u32);
            }
            let room = take(size, 1)?[0] as usize;
            give(size, attributes.len() as u32)?;
            if room < attributes.len() {
                // libva's "max num exceeded" is the answer its documentation names here.
                return Err(Status::MaxNumExceeded);
            }
            let written: Vec<_> = attributes
                .into_iter()
                .map(|(kind, flags, value)| SurfaceAttribute {
                    kind,
                    flags,
                    value_kind: VALUE_NUMBER,
                    gap: 0,
                    value: value as u64,
                })
                .collect();
            give_all(list, &written)
        })
    }
}

unsafe extern "C" fn create_context(
    context: Context,
    config: u32,
    width: c_int,
    height: c_int,
    _flag: c_int,
    targets: *mut u32,
    target_count: c_int,
    film: *mut u32,
) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            if film.is_null() {
                return Err(Status::InvalidParameter);
            }
            // The surfaces that it means to use. Only a hint, so none is no fault.
            let count = if targets.is_null() {
                0
            } else {
                count(target_count)?
            };
            let targets = take(targets, count)?;
            give(
                film,
                it.driver
                    .create_context(config, side(width)?, side(height)?, &targets)?,
            )
        })
    }
}

unsafe extern "C" fn destroy_context(context: Context, film: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe { call(context, |it| it.driver.destroy_context(film)) }
}

unsafe extern "C" fn create_buffer(
    context: Context,
    _film: u32,
    kind: u32,
    size: u32,
    elements: u32,
    data: *mut c_void,
    buffer: *mut u32,
) -> i32 {
    // SAFETY: `data` is null or has all the bytes, and they are the player's.
    unsafe {
        call(context, |it| {
            if buffer.is_null() {
                return Err(Status::InvalidParameter);
            }
            let fill = |bytes: &Shared| {
                if !data.is_null() {
                    let _ = bytes.copy_in(0, data.cast(), bytes.len());
                }
            };
            let id = it
                .driver
                .create_buffer(kind, size as usize, elements as usize, fill)?;
            give(buffer, id)
        })
    }
}

unsafe extern "C" fn buffer_set_num_elements(context: Context, _buffer: u32, _elements: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe { call(context, |_| Err(Status::Unimplemented)) }
}

unsafe extern "C" fn map_buffer(context: Context, buffer: u32, to: *mut *mut c_void) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe { call(context, |it| give(to, it.driver.map_buffer(buffer)?.cast())) }
}

unsafe extern "C" fn unmap_buffer(context: Context, buffer: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe { call(context, |it| it.driver.unmap_buffer(buffer)) }
}

unsafe extern "C" fn destroy_buffer(context: Context, buffer: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe {
        call(context, |it| {
            lent(it).remove(&buffer);
            it.driver.destroy_buffer(buffer)
        })
    }
}

unsafe extern "C" fn begin_picture(context: Context, film: u32, surface: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe { call(context, |it| it.driver.begin(film, surface)) }
}

unsafe extern "C" fn render_picture(context: Context, film: u32, buffers: *mut u32, size: c_int) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            it.driver.render(film, &take(buffers, count(size)?)?)
        })
    }
}

unsafe extern "C" fn end_picture(context: Context, film: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe { call(context, |it| it.driver.end(film)) }
}

unsafe extern "C" fn sync_surface(context: Context, surface: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe { sync_surface2(context, surface, u64::MAX) }
}

unsafe extern "C" fn sync_surface2(context: Context, surface: u32, nanoseconds: u64) -> i32 {
    // SAFETY: libva's context.
    unsafe {
        call(context, |it| {
            it.driver.wait(surface, Duration::from_nanos(nanoseconds))
        })
    }
}

unsafe extern "C" fn query_surface_status(context: Context, surface: u32, status: *mut u32) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            let is_decoding = it.driver.is_decoding(surface)?;
            give(
                status,
                if is_decoding {
                    SURFACE_RENDERING
                } else {
                    SURFACE_READY
                },
            )
        })
    }
}

fn image_format(depth: u8) -> ImageFormat {
    ImageFormat {
        fourcc: fourcc_of(depth),
        byte_order: LOWEST_BYTE_FIRST,
        bits_per_pixel: if depth > 8 { 24 } else { 12 },
        ..Default::default()
    }
}

fn describe(image: &Image) -> ImageDescription {
    ImageDescription {
        id: image.id,
        format: image_format(image.depth),
        buffer: image.buffer,
        width: image.width as u16,
        height: image.height as u16,
        size: image.size,
        planes: 2,
        pitches: [image.pitch, image.pitch, 0],
        offsets: [0, image.colour_at, 0],
        ..Default::default()
    }
}

unsafe extern "C" fn query_image_formats(context: Context, list: *mut ImageFormat, size: *mut c_int) -> i32 {
    // SAFETY: the player has room for `max_image_formats`, which `init` set to these two.
    unsafe {
        call(context, |_| {
            give_all(list, &[image_format(8), image_format(10)])?;
            give(size, 2)
        })
    }
}

unsafe extern "C" fn create_image(
    context: Context,
    format: *mut ImageFormat,
    width: c_int,
    height: c_int,
    image: *mut ImageDescription,
) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            if format.is_null() || image.is_null() {
                return Err(Status::InvalidParameter);
            }
            let depth = depth_of(field!(format, fourcc)).ok_or(Status::InvalidImageFormat)?;
            give(
                image,
                describe(&it.driver.create_image(side(width)?, side(height)?, depth)?),
            )
        })
    }
}

unsafe extern "C" fn derive_image(context: Context, surface: u32, image: *mut ImageDescription) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            if image.is_null() {
                return Err(Status::InvalidParameter);
            }
            give(image, describe(&it.driver.derive_image(surface)?))
        })
    }
}

unsafe extern "C" fn destroy_image(context: Context, image: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe {
        call(context, |it| {
            let buffer = it.driver.destroy_image(image)?;
            lent(it).remove(&buffer);
            Ok(())
        })
    }
}

unsafe extern "C" fn get_image(
    context: Context,
    surface: u32,
    x: c_int,
    y: c_int,
    width: u32,
    height: u32,
    image: u32,
) -> i32 {
    // SAFETY: libva's context.
    unsafe {
        call(context, |it| {
            it.driver.get_image(
                surface,
                Part {
                    x: side(x)?,
                    y: side(y)?,
                    width,
                    height,
                },
                image,
            )
        })
    }
}

fn lent(it: &Loaded) -> std::sync::MutexGuard<'_, BTreeMap<u32, OwnedFd>> {
    it.lent.lock().unwrap_or_else(|it| it.into_inner())
}

unsafe extern "C" fn acquire_buffer_handle(context: Context, buffer: u32, handle: *mut BufferHandle) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe {
        call(context, |it| {
            if handle.is_null() {
                return Err(Status::InvalidParameter);
            }
            // 0: the player takes what we have.
            let memory = field!(handle, memory);
            if memory != 0 && memory & MEMORY_DRM_PRIME == 0 {
                return Err(Status::UnsupportedMemory);
            }
            let Buffer::Picture(picture) = it.driver.buffer(buffer)? else {
                return Err(Status::InvalidBuffer);
            };
            let mut lent = lent(it);
            if lent.contains_key(&buffer) {
                return Err(Status::OperationFailed);
            }
            let file = picture
                .file()
                .try_clone_to_owned()
                .map_err(|_| Status::OperationFailed)?;
            let given = BufferHandle {
                handle: file.as_raw_fd() as u64,
                kind: IMAGE_BUFFER,
                memory: MEMORY_DRM_PRIME,
                size: picture.layout.size as u64,
                ..Default::default()
            };
            lent.insert(buffer, file);
            give(handle, given)
        })
    }
}

unsafe extern "C" fn release_buffer_handle(context: Context, buffer: u32) -> i32 {
    // SAFETY: libva's context.
    unsafe {
        call(context, |it| {
            lent(it).remove(&buffer).map(|_| ()).ok_or(Status::InvalidBuffer)
        })
    }
}

unsafe extern "C" fn export_surface_handle(
    context: Context,
    surface: u32,
    memory: u32,
    flags: u32,
    descriptor: *mut c_void,
) -> i32 {
    // SAFETY: for this kind of memory the descriptor is an `ExportedSurface` (va_drmcommon.h).
    unsafe {
        call(context, |it| {
            if memory != MEMORY_DRM_PRIME_2 {
                return Err(Status::UnsupportedMemory);
            }
            if descriptor.is_null() {
                return Err(Status::InvalidParameter);
            }
            let (is, picture) = it.driver.export(surface)?;
            let mut out = ExportedSurface {
                fourcc: fourcc_of(is.depth),
                width: is.width,
                height: is.height,
                object_count: 1,
                ..Default::default()
            };
            let (pitch, colour_at) = (picture.layout.pitch, picture.colour_at());
            if flags & EXPORT_COMPOSED_LAYERS != 0 {
                out.layer_count = 1;
                out.layers[0] = ExportedLayer {
                    format: fourcc_of(is.depth),
                    planes: 2,
                    offsets: [0, colour_at, 0, 0],
                    pitches: [pitch, pitch, 0, 0],
                    ..Default::default()
                };
            } else {
                // One layer for each plane: one sample, then two, in the DRM's names for them.
                let names = if is.depth > 8 {
                    [b"R16 ", b"GR32"]
                } else {
                    [b"R8  ", b"GR88"]
                };
                out.layer_count = 2;
                for (at, name) in names.into_iter().enumerate() {
                    out.layers[at] = ExportedLayer {
                        format: u32::from_le_bytes(*name),
                        planes: 1,
                        offsets: [[0, colour_at][at], 0, 0, 0],
                        pitches: [pitch, 0, 0, 0],
                        ..Default::default()
                    };
                }
            }
            // Last, since the file is the player's from here on.
            let file = picture
                .file()
                .try_clone_to_owned()
                .map_err(|_| Status::OperationFailed)?;
            // The modifier 0 is plain rows.
            out.objects[0] = ExportedObject {
                file: file.into_raw_fd(),
                size: picture.layout.size,
                modifier: 0,
            };
            give(descriptor.cast::<ExportedSurface>(), out)
        })
    }
}

// What libva wants every driver to have, and this one does not do.

unsafe extern "C" fn query_subpicture_formats(
    context: Context,
    _list: *mut ImageFormat,
    _flags: *mut u32,
    size: *mut u32,
) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe { call(context, |_| give(size, 0)) }
}

unsafe extern "C" fn query_display_attributes(context: Context, _list: *mut c_void, size: *mut c_int) -> i32 {
    // SAFETY: as in the module's rules.
    unsafe { call(context, |_| give(size, 0)) }
}

macro_rules! unimplemented_calls {
    ($($name:ident($($kind:ty),*);)*) => { $(
        unsafe extern "C" fn $name(_: Context, $(_: $kind),*) -> i32 {
            Status::Unimplemented as i32
        }
    )* };
}
unimplemented_calls! {
    set_image_palette(u32, *mut u8);
    put_image(u32, u32, c_int, c_int, u32, u32, c_int, c_int, u32, u32);
    create_subpicture(u32, *mut u32);
    destroy_subpicture(u32);
    set_subpicture_image(u32, u32);
    set_subpicture_chromakey(u32, u32, u32, u32);
    set_subpicture_global_alpha(u32, f32);
    associate_subpicture(u32, *mut u32, c_int, i16, i16, u16, u16, i16, i16, u16, u16, u32);
    deassociate_subpicture(u32, *mut u32, c_int);
    get_display_attributes(*mut c_void, c_int);
    set_display_attributes(*mut c_void, c_int);
}

/// What libva calls when a player opens a display with this driver.
///
/// # Safety
/// `context` is libva's, with a table to fill.
#[no_mangle]
pub unsafe extern "C" fn __vaDriverInit_1_0(context: Context) -> i32 {
    // No decoder that we can use: libva tells the player, which goes on with the processor.
    let Ok(Some(driver)) = catch_unwind(Driver::new) else {
        return Status::OperationFailed as i32;
    };
    // SAFETY: the caller's promise; nobody else has the context yet.
    let Some(context) = (unsafe { context.as_mut() }) else {
        return Status::InvalidParameter as i32;
    };
    // SAFETY: as above.
    let Some(table) = (unsafe { context.table.as_mut() }) else {
        return Status::InvalidParameter as i32;
    };
    context.version_major = 1;
    context.version_minor = 0;
    context.max_profiles = 32;
    context.max_entrypoints = 1;
    context.max_attributes = 32;
    context.max_image_formats = 2;
    context.max_subpicture_formats = 1;
    context.max_display_attributes = 1;
    context.vendor = c"Rouge video translator".as_ptr();

    table.terminate = Some(terminate);
    table.query_config_profiles = Some(query_config_profiles);
    table.query_config_entrypoints = Some(query_config_entrypoints);
    table.get_config_attributes = Some(get_config_attributes);
    table.create_config = Some(create_config);
    table.destroy_config = Some(destroy_config);
    table.query_config_attributes = Some(query_config_attributes);
    table.create_surfaces = Some(create_surfaces);
    table.destroy_surfaces = Some(destroy_surfaces);
    table.create_context = Some(create_context);
    table.destroy_context = Some(destroy_context);
    table.create_buffer = Some(create_buffer);
    table.buffer_set_num_elements = Some(buffer_set_num_elements);
    table.map_buffer = Some(map_buffer);
    table.unmap_buffer = Some(unmap_buffer);
    table.destroy_buffer = Some(destroy_buffer);
    table.begin_picture = Some(begin_picture);
    table.render_picture = Some(render_picture);
    table.end_picture = Some(end_picture);
    table.sync_surface = Some(sync_surface);
    table.query_surface_status = Some(query_surface_status);
    table.query_image_formats = Some(query_image_formats);
    table.create_image = Some(create_image);
    table.derive_image = Some(derive_image);
    table.destroy_image = Some(destroy_image);
    table.set_image_palette = Some(set_image_palette);
    table.get_image = Some(get_image);
    table.put_image = Some(put_image);
    table.query_subpicture_formats = Some(query_subpicture_formats);
    table.create_subpicture = Some(create_subpicture);
    table.destroy_subpicture = Some(destroy_subpicture);
    table.set_subpicture_image = Some(set_subpicture_image);
    table.set_subpicture_chromakey = Some(set_subpicture_chromakey);
    table.set_subpicture_global_alpha = Some(set_subpicture_global_alpha);
    table.associate_subpicture = Some(associate_subpicture);
    table.deassociate_subpicture = Some(deassociate_subpicture);
    table.query_display_attributes = Some(query_display_attributes);
    table.get_display_attributes = Some(get_display_attributes);
    table.set_display_attributes = Some(set_display_attributes);
    table.create_surfaces2 = Some(create_surfaces2);
    table.query_surface_attributes = Some(query_surface_attributes);
    table.acquire_buffer_handle = Some(acquire_buffer_handle);
    table.release_buffer_handle = Some(release_buffer_handle);
    table.export_surface_handle = Some(export_surface_handle);
    table.sync_surface2 = Some(sync_surface2);

    context.data = Box::into_raw(Box::new(Loaded {
        driver,
        lent: Mutex::default(),
    }))
    .cast();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decoder::Decoder;
    use std::mem::MaybeUninit;
    use std::ptr::{addr_of_mut, null_mut};

    const DEPTHS: [(i32, u8); 3] = [
        (PROFILE_HEVC_MAIN, 8),
        (PROFILE_HEVC_MAIN10, 8),
        (PROFILE_HEVC_MAIN10, 10),
    ];

    /// libva's side, with a decoder that is not there.
    struct Display(Box<DriverContext>);

    impl Display {
        fn new() -> Display {
            let loaded = Loaded {
                driver: Driver::of(Decoder::at("/dev/null".as_ref(), &DEPTHS)).unwrap(),
                lent: Mutex::default(),
            };
            Display(Box::new(DriverContext {
                data: Box::into_raw(Box::new(loaded)).cast(),
                table: null_mut(),
                other_tables: [null_mut(); 3],
                native_display: null_mut(),
                x11_screen: 0,
                version_major: 1,
                version_minor: 0,
                max_profiles: 0,
                max_entrypoints: 0,
                max_attributes: 0,
                max_image_formats: 0,
                max_subpicture_formats: 0,
                max_display_attributes: 0,
                vendor: std::ptr::null(),
            }))
        }
        fn context(&mut self) -> Context {
            &mut *self.0
        }
        fn config(&mut self, attributes: &[(u32, u32)]) -> Result<u32, i32> {
            let (mut config, count) = (0, attributes.len() as c_int);
            let mut list: Vec<_> = attributes
                .iter()
                .map(|(kind, value)| ConfigAttribute {
                    kind: *kind,
                    value: *value,
                })
                .collect();
            // SAFETY: a call as a player makes it, here and below.
            let status = unsafe {
                create_config(
                    self.context(),
                    PROFILE_HEVC_MAIN10,
                    ENTRYPOINT_DECODE,
                    list.as_mut_ptr(),
                    count,
                    &mut config,
                )
            };
            (status == 0).then_some(config).ok_or(status)
        }
        fn surface(&mut self, attribute: *mut SurfaceAttribute) -> i32 {
            let mut surface = 0;
            // SAFETY: as above.
            unsafe { create_surfaces2(self.context(), RT_YUV420, 64, 64, &mut surface, 1, attribute, 1) }
        }
    }

    impl Drop for Display {
        fn drop(&mut self) {
            // SAFETY: as above, the last one.
            unsafe { terminate(self.context()) };
        }
    }

    /// As a player has it on its stack: nothing is written yet. Miri finds a read of what is not.
    fn blank<T>() -> MaybeUninit<T> {
        MaybeUninit::uninit()
    }

    #[test]
    fn only_what_the_player_wrote_is_read() {
        let mut display = Display::new();
        let config = display.config(&[]).unwrap();
        // SAFETY: as a player does, with what the call does not read left as it was.
        unsafe {
            let mut asked = blank::<[ConfigAttribute; 2]>();
            let first = asked.as_mut_ptr().cast::<ConfigAttribute>();
            addr_of_mut!((*first).kind).write(CONFIG_RT_FORMAT);
            addr_of_mut!((*first.add(1)).kind).write(77);
            let status = get_config_attributes(
                display.context(),
                PROFILE_HEVC_MAIN10,
                ENTRYPOINT_DECODE,
                first,
                2,
            );
            assert_eq!(status, 0);
            let [offered, unknown] = asked.assume_init();
            assert_eq!(offered.value, RT_YUV420 | RT_YUV420_10);
            assert_eq!(unknown.value, ATTRIBUTE_NOT_SUPPORTED);

            let mut size = blank::<u32>();
            let status = query_surface_attributes(display.context(), config, null_mut(), size.as_mut_ptr());
            assert_eq!((status, size.assume_init()), (0, 7));

            let mut format = blank::<ImageFormat>();
            addr_of_mut!((*format.as_mut_ptr()).fourcc).write(fourcc_of(8));
            let mut image = blank::<ImageDescription>();
            let status = create_image(display.context(), format.as_mut_ptr(), 64, 64, image.as_mut_ptr());
            assert_eq!(status, 0);
            let image = image.assume_init();

            // No picture's memory, so it cannot be lent; the request is read before that.
            let mut handle = blank::<BufferHandle>();
            addr_of_mut!((*handle.as_mut_ptr()).memory).write(MEMORY_DRM_PRIME);
            let status = acquire_buffer_handle(display.context(), image.buffer, handle.as_mut_ptr());
            assert_eq!(status, Status::InvalidBuffer as i32);
            assert_eq!(destroy_image(display.context(), image.id), 0);
        }
    }

    #[test]
    fn a_surfaces_attribute_is_read_as_what_it_is() {
        let mut display = Display::new();
        let linear = 0u64;
        let mut wanted = ModifierList {
            count: 1,
            modifiers: &linear,
        };
        let mut attribute = |kind, value: Result<u32, *mut ModifierList>| {
            let mut it = blank::<SurfaceAttribute>();
            let at = it.as_mut_ptr();
            // SAFETY: inside the structure. The flags stay unwritten: they say nothing for us.
            unsafe {
                addr_of_mut!((*at).kind).write(kind);
                match value {
                    Ok(number) => {
                        addr_of_mut!((*at).value_kind).write(VALUE_NUMBER);
                        addr_of_mut!((*at).value).cast::<u32>().write(number);
                    }
                    Err(pointer) => {
                        addr_of_mut!((*at).value_kind).write(VALUE_POINTER);
                        addr_of_mut!((*at).value)
                            .cast::<*mut ModifierList>()
                            .write(pointer);
                    }
                }
            }
            display.surface(at)
        };
        assert_eq!(attribute(SURFACE_PIXEL_FORMAT, Ok(fourcc_of(10))), 0);
        let unknown = Status::UnsupportedFormat as i32;
        assert_eq!(attribute(SURFACE_PIXEL_FORMAT, Ok(1)), unknown);
        // A pointer where a number belongs is no format, and a number is no address.
        let wrong = Status::InvalidParameter as i32;
        assert_eq!(attribute(SURFACE_PIXEL_FORMAT, Err(null_mut())), wrong);
        assert_eq!(attribute(SURFACE_MEMORY_TYPE, Err(null_mut())), wrong);
        assert_eq!(attribute(SURFACE_MODIFIERS, Ok(4096)), wrong);
        assert_eq!(attribute(SURFACE_EXTERNAL_MEMORY, Ok(4096)), wrong);
        assert_eq!(attribute(SURFACE_MODIFIERS, Err(null_mut())), 0);
        assert_eq!(attribute(SURFACE_MODIFIERS, Err(&mut wanted)), 0);
        let brought = Status::UnsupportedMemory as i32;
        assert_eq!(attribute(SURFACE_EXTERNAL_MEMORY, Err(&mut wanted)), brought);
        let tiled = 1u64;
        wanted.modifiers = &tiled;
        let other = Status::AttributeNotSupported as i32;
        assert_eq!(attribute(SURFACE_MODIFIERS, Err(&mut wanted)), other);
    }

    #[test]
    fn a_configuration_answers_with_what_was_accepted() {
        let mut display = Display::new();
        let mut answer = |attributes: &[(u32, u32)]| {
            let config = display.config(attributes)?;
            let (mut profile, mut entrypoint, mut size) = (0, 0, 0);
            let (mut list, mut count) = ([ConfigAttribute::default(); 32], 0);
            // SAFETY: as a player does; the list has the room that `init` promises.
            unsafe {
                let status = query_config_attributes(
                    display.context(),
                    config,
                    &mut profile,
                    &mut entrypoint,
                    list.as_mut_ptr(),
                    &mut size,
                );
                assert_eq!((status, profile), (0, PROFILE_HEVC_MAIN10));
                query_surface_attributes(display.context(), config, null_mut(), &mut count);
            }
            let formats = list.iter().find(|it| it.kind == CONFIG_RT_FORMAT).unwrap();
            // Of the surface's attributes, five are not about the depth.
            Ok((formats.value, count - 5))
        };
        assert_eq!(answer(&[]), Ok((RT_YUV420 | RT_YUV420_10, 2)));
        assert_eq!(answer(&[(CONFIG_RT_FORMAT, RT_YUV420)]), Ok((RT_YUV420, 1)));
        assert_eq!(
            answer(&[(CONFIG_SLICE_MODE, SLICE_MODE_NORMAL)]).map(|it| it.1),
            Ok(2)
        );
        // Slices whose headers the player leaves to us; and 4:4:4.
        let refused = Status::AttributeNotSupported as i32;
        assert_eq!(answer(&[(CONFIG_SLICE_MODE, 2)]), Err(refused));
        let refused = Status::UnsupportedFormat as i32;
        assert_eq!(answer(&[(CONFIG_RT_FORMAT, 4)]), Err(refused));
    }

    #[test]
    fn a_buffer_is_filled_before_it_has_a_number() {
        let mut display = Display::new();
        let from: Vec<u8> = (0..100).collect();
        let (mut buffer, mut to) = (0, null_mut());
        // SAFETY: as a player does.
        unsafe {
            let data = from.as_ptr() as *mut c_void;
            assert_eq!(
                create_buffer(display.context(), 0, 5, 25, 4, data, &mut buffer),
                0
            );
            assert_eq!(map_buffer(display.context(), buffer, &mut to), 0);
            assert_eq!(std::slice::from_raw_parts(to.cast::<u8>(), 100), from);
            // Nothing to copy, and an address that is none.
            let nowhere = std::ptr::dangling_mut::<u64>().cast();
            assert_eq!(
                create_buffer(display.context(), 0, 5, 0, 4, nowhere, &mut buffer),
                0
            );
        }
    }

    #[test]
    fn two_threads_may_copy_into_one_buffer() {
        let shared = Shared::new(1 << 12).unwrap();
        std::thread::scope(|scope| {
            for value in 1..=2 {
                let shared = &shared;
                scope.spawn(move || {
                    let from = [value; 1 << 12];
                    for _ in 0..8 {
                        // SAFETY: memory of this thread's own, with as many bytes.
                        assert!(unsafe { shared.copy_in(0, from.as_ptr(), from.len()) });
                        let seen = shared.copy_out();
                        assert!(
                            seen.iter().all(|it| *it == seen[0]),
                            "half of one, half of the other"
                        );
                    }
                });
            }
        });
    }
}
