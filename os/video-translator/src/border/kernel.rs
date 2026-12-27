//! The kernel's calls, each with its structure, safe to use from the rest. What to call and when
//! is decided elsewhere. Pages of the "Linux Media Infrastructure userspace API" are named where
//! a call follows them closely.
use super::kernel_abi::*;
use super::plain::{bytes, read, zeroed, Shared, Writable};
use crate::formats::{Ability, Control};
use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Result};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Instant;

/// The two queues of a decoder. The names are ours: V4L2 calls them OUTPUT and CAPTURE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The film's data, on its way to the decoder.
    Film,
    /// The decoded pictures, on their way back.
    Pictures,
}

/// Where a queue's memory comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    /// The decoder makes it.
    Own,
    /// It is handed over with each buffer.
    Lent,
}

/// How a queue's buffers are laid out, as the decoder says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    pub pixel_format: u32,
    /// Bytes from one row to the next.
    pub pitch: u32,
    /// Bytes of the whole buffer.
    pub size: u32,
    /// Whether the rows are one picture's, and not those of two fields.
    pub is_whole: bool,
}

/// A buffer that came back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Done {
    pub index: u32,
    pub is_broken: bool,
}

/// # Safety
/// `call` must be one whose structure is `T`, and pointers inside `value` must fit what they say.
unsafe fn ask<T: Writable>(file: BorrowedFd, call: u64, value: &mut T) -> Result<()> {
    // SAFETY: the caller's promise; the file is open for as long as it is borrowed.
    until_heard(|| unsafe { libc::ioctl(file.as_raw_fd(), call as _, value as *mut T) })
}

/// Makes a call again for as long as a signal of the player's interrupts it.
fn until_heard(mut call: impl FnMut() -> i32) -> Result<()> {
    loop {
        if call() >= 0 {
            return Ok(());
        }
        let error = Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

fn unsupported(what: &'static str) -> Error {
    Error::new(ErrorKind::Unsupported, what)
}

fn open(path: &Path) -> Result<OwnedFd> {
    // Miri, which runs some of the tests, does not know this flag.
    let flags = if cfg!(miri) { 0 } else { libc::O_NONBLOCK };
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(flags)
        .open(path)?;
    Ok(file.into())
}

/// One opening of a decoder's video file: a decoder of its own, with its own queues.
pub struct Video {
    file: OwnedFd,
    /// Whether it takes the calls' newer form, with planes; the meaning is the same.
    has_planes: bool,
}

/// A plain number stands in the call's own structure, everything else behind a pointer. A list
/// with one entry is a list all the same.
fn plain_number(control: &Control) -> Option<u32> {
    let number = control.value[..].try_into().ok().map(u32::from_le_bytes);
    number.filter(|_| control.id != HEVC_ENTRY_POINT_OFFSETS)
}

impl Video {
    /// Fails for a device that is no decoder of the kind we speak to.
    pub fn open(path: &Path) -> Result<Video> {
        let file = open(path)?;
        let mut capability = Capability::default();
        // SAFETY: QUERYCAP's structure.
        unsafe { ask(file.as_fd(), QUERYCAP, &mut capability)? };
        let has = if capability.capabilities & CAP_DEVICE_CAPS != 0 {
            capability.device_caps
        } else {
            capability.capabilities
        };
        if has & CAP_STREAMING == 0 || has & (CAP_VIDEO_M2M | CAP_VIDEO_M2M_MPLANE) == 0 {
            return Err(unsupported("not a decoder"));
        }
        Ok(Video {
            file,
            has_planes: has & CAP_VIDEO_M2M_MPLANE != 0,
        })
    }

    fn kind(&self, side: Side) -> u32 {
        match (side, self.has_planes) {
            (Side::Film, false) => BUF_TYPE_OUTPUT,
            (Side::Film, true) => BUF_TYPE_OUTPUT_MPLANE,
            (Side::Pictures, false) => BUF_TYPE_CAPTURE,
            (Side::Pictures, true) => BUF_TYPE_CAPTURE_MPLANE,
        }
    }

    /// The pixel formats that a queue takes now.
    pub fn formats(&self, side: Side) -> Vec<u32> {
        // A driver that never ends its list must not hold us.
        (0..64)
            .map_while(|index| {
                let mut format = FormatDescription {
                    index,
                    kind: self.kind(side),
                    ..Default::default()
                };
                // SAFETY: ENUM_FMT's structure.
                unsafe { ask(self.file.as_fd(), ENUM_FMT, &mut format).ok()? };
                Some(format.pixel_format)
            })
            .collect()
    }

    pub fn layout(&self, side: Side) -> Result<Layout> {
        let mut format = PictureFormat {
            kind: self.kind(side),
            ..Default::default()
        };
        // SAFETY: G_FMT's structure.
        unsafe { ask(self.file.as_fd(), G_FMT, &mut format)? };
        self.read_layout(&format)
    }

    /// Asks for a layout; the answer is what the decoder made of it.
    pub fn set_layout(&self, side: Side, wanted: &Layout) -> Result<Layout> {
        let mut format = PictureFormat {
            kind: self.kind(side),
            ..Default::default()
        };
        let body = if self.has_planes {
            let mut planes = [[0; 5]; 8];
            planes[0] = [wanted.size, wanted.pitch, 0, 0, 0];
            let body = ManyPlanes {
                width: wanted.width,
                height: wanted.height,
                pixel_format: wanted.pixel_format,
                field: FIELD_NONE,
                planes,
                plane_count: 1,
                ..Default::default()
            };
            bytes(&body).to_vec()
        } else {
            let body = OnePlane {
                width: wanted.width,
                height: wanted.height,
                pixel_format: wanted.pixel_format,
                field: FIELD_NONE,
                bytes_per_line: wanted.pitch,
                size: wanted.size,
                ..Default::default()
            };
            bytes(&body).to_vec()
        };
        for (to, from) in format.body.iter_mut().zip(body.as_chunks().0) {
            *to = u64::from_ne_bytes(*from);
        }
        // SAFETY: S_FMT's structure.
        unsafe { ask(self.file.as_fd(), S_FMT, &mut format)? };
        self.read_layout(&format)
    }

    fn read_layout(&self, format: &PictureFormat) -> Result<Layout> {
        let body = bytes(&format.body);
        if self.has_planes {
            let it: ManyPlanes = read(body).unwrap_or_else(zeroed);
            if it.plane_count != 1 {
                return Err(unsupported("pictures in several pieces of memory"));
            }
            let [size, pitch, ..] = it.planes[0];
            Ok(Layout {
                width: it.width,
                height: it.height,
                pixel_format: it.pixel_format,
                pitch,
                size,
                is_whole: it.field <= FIELD_NONE,
            })
        } else {
            let it: OnePlane = read(body).unwrap_or_else(zeroed);
            let (pitch, size) = (it.bytes_per_line, it.size);
            Ok(Layout {
                width: it.width,
                height: it.height,
                pixel_format: it.pixel_format,
                pitch,
                size,
                is_whole: it.field <= FIELD_NONE,
            })
        }
    }

    /// The decoder's controls for the stateless formats ("VIDIOC_QUERYCTRL").
    pub fn abilities(&self, menus: &[u32]) -> BTreeMap<u32, Ability> {
        const STATELESS: std::ops::Range<u32> = 0x00a4_0000..0x00a5_0000;
        let mut found = BTreeMap::new();
        let mut id = STATELESS.start;
        for _ in 0..1024 {
            let mut query = QueryExtControl {
                id: id | CTRL_FLAG_NEXT,
                ..Default::default()
            };
            // SAFETY: QUERY_EXT_CTRL's structure.
            let answer = unsafe { ask(self.file.as_fd(), QUERY_EXT_CTRL, &mut query) };
            // The next one is always higher; anything else would go round for ever.
            if answer.is_err() || query.id <= id || !STATELESS.contains(&query.id) {
                break;
            }
            id = query.id;
            found.extend(self.ability(&query));
        }
        // By their names, not from a walk: the class they are in holds the encoders' controls too.
        for menu in menus {
            let mut query = QueryExtControl {
                id: *menu,
                ..Default::default()
            };
            // SAFETY: QUERY_EXT_CTRL's structure.
            if unsafe { ask(self.file.as_fd(), QUERY_EXT_CTRL, &mut query) }.is_ok() {
                found.extend(self.ability(&query));
            }
        }
        found
    }

    fn ability(&self, query: &QueryExtControl) -> Option<(u32, Ability)> {
        let is_list = query.flags & CTRL_FLAG_DYNAMIC_ARRAY != 0;
        let ability = || Ability {
            minimum: query.minimum,
            maximum: query.maximum,
            choices: if query.kind == CTRL_TYPE_MENU {
                self.choices(query)
            } else {
                Vec::new()
            },
            entries: if is_list { query.sizes[0] } else { query.elements },
        };
        (query.flags & CTRL_FLAG_DISABLED == 0).then(|| (query.id, ability()))
    }

    fn choices(&self, control: &QueryExtControl) -> Vec<i64> {
        let has = |index: &i64| {
            let mut query = QueryMenu {
                id: control.id,
                index: *index as u32,
                ..Default::default()
            };
            // SAFETY: QUERYMENU's structure.
            unsafe { ask(self.file.as_fd(), QUERYMENU, &mut query).is_ok() }
        };
        (control.minimum.max(0)..=control.maximum.min(63))
            .filter(has)
            .collect()
    }

    /// Sets controls: for one request, or at once.
    pub fn set(&self, controls: &[Control], request: Option<&Request>) -> Result<()> {
        let mut list: Vec<ExtControl> = controls
            .iter()
            .map(|it| {
                let address = it.value.as_ptr() as u64;
                let (size, value) = match plain_number(it) {
                    Some(number) => (0, [number, 0]),
                    None => (it.value.len() as u32, [address as u32, (address >> 32) as u32]),
                };
                ExtControl {
                    id: it.id,
                    size,
                    reserved: 0,
                    value,
                }
            })
            .collect();
        let mut all = ExtControls {
            which: if request.is_some() {
                CTRL_WHICH_REQUEST
            } else {
                CTRL_WHICH_CURRENT
            },
            count: list.len() as u32,
            request: request.map_or(0, |it| it.file.as_raw_fd()),
            controls: list.as_mut_ptr() as u64,
            ..Default::default()
        };
        // SAFETY: S_EXT_CTRLS' structure; `list` and the values it points to outlive the call,
        // with the sizes said, and the kernel only reads the values of a control that is set.
        unsafe { ask(self.file.as_fd(), S_EXT_CTRLS, &mut all) }
    }

    /// Makes a queue's buffers; says how many there are. 0 gives them back.
    pub fn reserve(&self, side: Side, memory: Memory, count: u32) -> Result<u32> {
        let memory = if memory == Memory::Own {
            MEMORY_MMAP
        } else {
            MEMORY_DMABUF
        };
        let mut wanted = RequestBuffers {
            count,
            kind: self.kind(side),
            memory,
            ..Default::default()
        };
        // SAFETY: REQBUFS' structure.
        unsafe { ask(self.file.as_fd(), REQBUFS, &mut wanted)? };
        Ok(wanted.count)
    }

    pub fn stream(&self, side: Side, is_on: bool) -> Result<()> {
        let mut kind = self.kind(side);
        // SAFETY: both calls take a pointer to a 32-bit number.
        unsafe {
            ask(
                self.file.as_fd(),
                if is_on { STREAMON } else { STREAMOFF },
                &mut kind,
            )
        }
    }

    /// One of the decoder's own picture buffers, as a file that others can use.
    pub fn export(&self, index: u32) -> Result<OwnedFd> {
        let flags = (libc::O_RDWR | libc::O_CLOEXEC) as u32;
        let mut wanted = ExportBuffer {
            kind: self.kind(Side::Pictures),
            index,
            flags,
            ..Default::default()
        };
        wanted.file = -1;
        // SAFETY: EXPBUF's structure.
        unsafe { ask(self.file.as_fd(), EXPBUF, &mut wanted)? };
        if wanted.file < 0 {
            return Err(unsupported("no file for a buffer"));
        }
        // SAFETY: the kernel just opened it for us, and nobody else has it.
        Ok(unsafe { OwnedFd::from_raw_fd(wanted.file) })
    }

    /// One of the film's buffers, to write into.
    pub fn map(&self, index: u32) -> Result<Mapped> {
        let empty = Buffer {
            index,
            kind: self.kind(Side::Film),
            memory: MEMORY_MMAP,
            ..Default::default()
        };
        let (buffer, plane) = self.exchange(QUERYBUF, empty, Plane::default())?;
        let (offset, size) = if self.has_planes {
            (plane.place as u32, plane.length)
        } else {
            (buffer.place as u32, buffer.length)
        };
        Mapped::new(self.file.as_fd(), offset as i64, size as usize)
    }

    /// Hands the first `used` bytes of a film's buffer to a request.
    pub fn queue_film(
        &self,
        index: u32,
        used: u32,
        time: u64,
        is_continued: bool,
        request: &Request,
    ) -> Result<()> {
        let buffer = Buffer {
            index,
            kind: self.kind(Side::Film),
            used,
            flags: BUF_FLAG_REQUEST_FD | if is_continued { BUF_FLAG_HOLD_CAPTURE } else { 0 },
            field: FIELD_NONE,
            seconds: (time / 1_000_000_000) as i64,
            microseconds: (time % 1_000_000_000 / 1000) as i64,
            memory: MEMORY_MMAP,
            request: request.file.as_raw_fd(),
            ..Default::default()
        };
        self.exchange(
            QBUF,
            buffer,
            Plane {
                used,
                ..Default::default()
            },
        )
        .map(|_| ())
    }

    /// Hands a picture's memory to the decoder; `size` is the memory's.
    pub fn queue_picture(&self, index: u32, memory: BorrowedFd, size: u32) -> Result<()> {
        let place = memory.as_raw_fd() as u64;
        let buffer = Buffer {
            index,
            kind: self.kind(Side::Pictures),
            field: FIELD_NONE,
            memory: MEMORY_DMABUF,
            place,
            length: size,
            ..Default::default()
        };
        self.exchange(
            QBUF,
            buffer,
            Plane {
                length: size,
                place,
                ..Default::default()
            },
        )
        .map(|_| ())
    }

    /// A buffer that is done, if there is one; never waits.
    pub fn take(&self, side: Side, memory: Memory) -> Result<Option<Done>> {
        let memory = if memory == Memory::Own {
            MEMORY_MMAP
        } else {
            MEMORY_DMABUF
        };
        let empty = Buffer {
            kind: self.kind(side),
            memory,
            ..Default::default()
        };
        match self.exchange(DQBUF, empty, Plane::default()) {
            Ok((buffer, _)) => Ok(Some(Done {
                index: buffer.index,
                is_broken: buffer.flags & BUF_FLAG_ERROR != 0,
            })),
            Err(error) if error.kind() == ErrorKind::WouldBlock => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// QUERYBUF, QBUF and DQBUF: a buffer goes in and comes back, with its plane where there is one.
    fn exchange(&self, call: u64, mut buffer: Buffer, mut plane: Plane) -> Result<(Buffer, Plane)> {
        if self.has_planes {
            buffer.used = 0;
            buffer.length = 1;
            buffer.place = &mut plane as *mut Plane as u64;
        }
        // SAFETY: the three calls take a v4l2_buffer; its one plane outlives the call.
        unsafe { ask(self.file.as_fd(), call, &mut buffer)? };
        Ok((buffer, plane))
    }
}

/// The media file that belongs to a decoder: it makes requests.
pub struct Media(OwnedFd);

impl Media {
    pub fn open(path: &Path) -> Result<Media> {
        Ok(Media(open(path)?))
    }

    pub fn request(&self) -> Result<Request> {
        let mut file = -1i32;
        // SAFETY: the call writes one file number ("ioctl MEDIA_IOC_REQUEST_ALLOC").
        unsafe { ask(self.0.as_fd(), MEDIA_REQUEST_ALLOC, &mut file)? };
        if file < 0 {
            return Err(unsupported("no file for a request"));
        }
        // SAFETY: the kernel just opened it for us, and nobody else has it.
        Ok(Request {
            file: unsafe { OwnedFd::from_raw_fd(file) },
        })
    }
}

/// Controls and data that the decoder takes together.
pub struct Request {
    file: OwnedFd,
}

impl Request {
    fn call(&self, call: u64) -> Result<()> {
        // SAFETY: MEDIA_REQUEST_QUEUE and MEDIA_REQUEST_REINIT take no argument.
        until_heard(|| unsafe { libc::ioctl(self.file.as_raw_fd(), call as _) })
    }

    pub fn queue(&self) -> Result<()> {
        self.call(MEDIA_REQUEST_QUEUE)
    }

    /// Empties it, so that it can be used again. Fails while the decoder has it.
    pub fn renew(&self) -> Result<()> {
        self.call(MEDIA_REQUEST_REINIT)
    }

    /// Waits until the decoder is done with it; false if that is not so by `until`.
    pub fn wait(&self, until: Instant) -> Result<bool> {
        loop {
            // Rounded up, so that the last part of a millisecond is no busy loop.
            let left = until
                .saturating_duration_since(Instant::now())
                .as_micros()
                .div_ceil(1000);
            let mut poll = libc::pollfd {
                fd: self.file.as_raw_fd(),
                events: libc::POLLPRI,
                revents: 0,
            };
            // SAFETY: one structure, as said.
            match unsafe { libc::poll(&mut poll, 1, left.min(60_000) as i32) } {
                0 => return Ok(false),
                1.. if poll.revents & libc::POLLPRI != 0 => return Ok(true),
                1.. => return Err(Error::other("a request that cannot be waited for")),
                _ => {
                    let error = Error::last_os_error();
                    if error.kind() != ErrorKind::Interrupted {
                        return Err(error);
                    }
                }
            }
        }
    }
}

/// Memory shared with the decoder, or with others.
pub struct Mapped {
    at: *mut u8,
    size: usize,
}

// SAFETY: the memory belongs to the process, not to a thread, and is only copied in and out.
unsafe impl Send for Mapped {}
// SAFETY: what a shared reference allows only reads.
unsafe impl Sync for Mapped {}

impl Mapped {
    fn new(file: BorrowedFd, offset: i64, size: usize) -> Result<Mapped> {
        let access = libc::PROT_READ | libc::PROT_WRITE;
        // SAFETY: a new mapping, at a place the kernel chooses.
        let at = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                size,
                access,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                offset,
            )
        };
        if at == libc::MAP_FAILED {
            return Err(Error::last_os_error());
        }
        Ok(Mapped { at: at.cast(), size })
    }

    /// The memory behind a picture's file. Its real size is checked: a read past it would end the
    /// player.
    pub fn picture(file: BorrowedFd, size: usize) -> Result<Mapped> {
        // SAFETY: only moves the file's position, which nothing uses.
        let real = unsafe { libc::lseek(file.as_raw_fd(), 0, libc::SEEK_END) };
        if real < 0 || (real as u64) < size as u64 {
            return Err(unsupported("a picture's memory that is too small"));
        }
        Mapped::new(file, 0, size)
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn pointer(&self) -> *mut u8 {
        self.at
    }

    fn has(&self, at: usize, size: usize) -> bool {
        at.checked_add(size).is_some_and(|end| end <= self.size)
    }

    /// Copies `from` in at `at`; false, and nothing copied, if it does not fit.
    #[must_use]
    pub fn copy_in(&mut self, at: usize, from: &[u8]) -> bool {
        let fits = self.has(at, from.len());
        if fits {
            // SAFETY: inside the mapping, which no slice of ours can overlap.
            unsafe { std::ptr::copy_nonoverlapping(from.as_ptr(), self.at.add(at), from.len()) }
        }
        fits
    }

    /// Copies `size` bytes from `at` on to `to_at` in `to`; false, and nothing copied, if they are
    /// not all inside both.
    #[must_use]
    pub fn copy_to(&self, at: usize, to: &Shared, to_at: usize, size: usize) -> bool {
        // SAFETY: inside the mapping, which is other memory than the box. What the decoder may still
        // write there is only looked at when it is done.
        self.has(at, size) && unsafe { to.copy_in(to_at, self.at.add(at), size) }
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        // SAFETY: the mapping made in `new`; whoever holds `pointer` was told to stop using it.
        unsafe { libc::munmap(self.at.cast(), self.size) };
    }
}

/// Tells the kernel that the processor starts or stops looking at a picture's memory ("CPU Access
/// to DMA Buffer Objects").
pub fn sync(file: BorrowedFd, is_start: bool) -> Result<()> {
    let mut flags = DMA_BUF_SYNC_READ | DMA_BUF_SYNC_WRITE | if is_start { 0 } else { DMA_BUF_SYNC_END };
    // SAFETY: the call reads one 64-bit number.
    unsafe { ask(file, DMA_BUF_SYNC, &mut flags) }
}

const _: () = assert!(size_of::<usize>() == 8, "pointers are 64-bit numbers here");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_with_one_entry_is_no_plain_number() {
        let number = |id| {
            plain_number(&Control {
                id,
                value: vec![7, 0, 0, 0],
            })
        };
        assert_eq!(number(HEVC_DECODE_MODE), Some(7));
        assert_eq!(number(HEVC_ENTRY_POINT_OFFSETS), None);
    }

    #[test]
    fn an_interrupted_call_is_made_again() {
        let mut left = 3;
        let mut call = |end: i32, error: i32| {
            until_heard(|| {
                left -= 1;
                // SAFETY: this thread's own number.
                unsafe { *libc::__errno_location() = if left > 0 { libc::EINTR } else { error } };
                if left > 0 {
                    -1
                } else {
                    end
                }
            })
        };
        assert!(call(0, 0).is_ok());
        assert_eq!(
            call(-1, libc::EBUSY).unwrap_err().raw_os_error(),
            Some(libc::EBUSY)
        );
    }
}
