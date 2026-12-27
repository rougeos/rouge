//! What the pictures of all windows cost as the computer shuts down (T426, step 6; a trial, see
//! test/pictures/README.md): the copy out of the graphics card, the packing and the writing, each
//! apart, and then all of it as it would be built. It draws with the card as the compositor does,
//! into pictures of its own; no screen and no session is touched.
//!
//!     picture-cost --packers          zstd beside PNG, on the processor alone
//!     picture-cost [--rounds N] [--rest MS] [--counts 1,5,20] [--size WxH] [--folder DIR]

use std::{
    fs::{self, File},
    io::Write,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        egl::{EGLContext, EGLDevice, EGLDisplay},
        renderer::{
            Bind, ExportMem, Frame, ImportMem, Offscreen, Renderer, TextureFilter,
            gles::{Capability, GlesMapping, GlesRenderer, GlesTexture, ffi},
        },
    },
    utils::{Buffer, Physical, Rectangle, Size, Transform},
};

type Fails<T> = Result<T, Box<dyn std::error::Error>>;

/// The threads that pack and write, beside the one that draws.
const THREADS: usize = 4;

// ------------------------------------------------------------------ what a window shows

struct Chance(u64);
impl Chance {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 24) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shows {
    /// Flat areas and lines of text.
    Text,
    /// A photograph, with its grain: what packs worst.
    Photo,
}

fn content(shows: Shows, seed: u64, w: usize, h: usize) -> Vec<u8> {
    let mut chance = Chance(0x9e37_79b9_7f4a_7c15 ^ (seed + 1).wrapping_mul(0x2545_f491_4f6c_dd1d));
    let mut px = vec![255u8; w * h * 4];
    if shows == Shows::Photo {
        let at = [seed as f32 * 0.7, seed as f32 * 1.3, 2.0];
        for (i, p) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
            for (c, v) in p.iter_mut().take(3).enumerate() {
                let light = ((x * 5.0 + at[c]).sin() + (y * 7.0 + x * 3.0 + at[(c + 1) % 3]).cos()) * 55.0 + 128.0;
                *v = (light + chance.below(17) as f32 - 8.0).clamp(0.0, 255.0) as u8;
            }
        }
        return px;
    }
    let is_dark = seed % 3 == 2;
    let (back, side, ink) = if is_dark { (30, 42, 225) } else { (252, 238, 40) };
    let mut fill = |x0: usize, y0: usize, x1: usize, y1: usize, v: u8| {
        for y in y0..y1.min(h) {
            for p in px[y * w * 4..][..w * 4].as_chunks_mut::<4>().0[x0.min(w)..x1.min(w)].iter_mut() {
                *p = [v, v, v.saturating_add(3), 255];
            }
        }
    };
    fill(0, 0, w, h, back);
    fill(0, 0, w / 4, h, side);
    fill(0, 0, w, 88, side);
    // Letters of 4 by 6 dots, from an alphabet of 40, in words and lines of any length.
    let letters: Vec<u32> = (0..40).map(|_| chance.next() | 0x11_1000).collect();
    for (from, to) in [(32, w / 4 - 32), (w / 4 + 48, w - 48)] {
        for y in (120..h.saturating_sub(40)).step_by(44) {
            let end = from + (to - from) * (30 + chance.below(70) as usize) / 100;
            let mut x = from;
            while x < end {
                for _ in 0..2 + chance.below(9) {
                    let letter = letters[chance.below(40) as usize];
                    for dot in (0..24).filter(|d| letter >> d & 1 == 1) {
                        let (dx, dy) = (x + dot % 4 * 3, y + dot / 4 * 4);
                        fill(dx, dy, dx + 3, dy + 4, ink);
                        // Its soft edge.
                        fill(dx + 3, dy, dx + 4, dy + 4, ink / 2 + back / 2);
                    }
                    x += 16;
                }
                x += 10;
            }
        }
    }
    px
}

// ------------------------------------------------------------------ the copy

#[derive(Clone, Copy, PartialEq)]
enum Order {
    /// All are drawn and asked for, then all are fetched.
    AllAtOnce,
    OneAfterTheOther,
}

#[derive(Clone, Copy, PartialEq)]
enum Memory {
    /// The library's `copy_framebuffer`, whose memory is asked for as if it were written by us.
    Librarys,
    /// Asked for as memory that we read.
    ForReading,
}

enum Asked {
    Librarys(GlesMapping),
    ForReading(u32),
}

/// A window's picture at half its size, drawn and asked for. The card is at work on it then.
fn ask(r: &mut GlesRenderer, window: &GlesTexture, half: Size<i32, Buffer>, memory: Memory) -> Fails<(GlesTexture, Asked)> {
    let mut small = Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, half)?;
    let size: Size<i32, Physical> = (half.w, half.h).into();
    let asked = {
        let mut target = r.bind(&mut small)?;
        let mut frame = r.render(&mut target, size, Transform::Normal)?;
        let all = Rectangle::from_size(size);
        let from = Rectangle::from_size((f64::from(half.w * 2), f64::from(half.h * 2)).into());
        frame.render_texture_from_to(window, from, all, &[all], &[], Transform::Normal, 1.0, None, &[])?;
        // Not waited for: the copy comes after it in the same context.
        let _ = frame.finish()?;
        match memory {
            Memory::Librarys => Some(r.copy_framebuffer(&target, Rectangle::from_size(half), Fourcc::Abgr8888)?),
            Memory::ForReading => None,
        }
    };
    let asked = match asked {
        Some(mapping) => Asked::Librarys(mapping),
        None => {
            let tex = small.tex_id();
            Asked::ForReading(r.with_context(|gl| {
                let (mut frame, mut buffer) = (0, 0);
                // SAFETY: the context is current, and all names are ours.
                unsafe {
                    gl.GenFramebuffers(1, &mut frame);
                    gl.BindFramebuffer(ffi::FRAMEBUFFER, frame);
                    gl.FramebufferTexture2D(ffi::FRAMEBUFFER, ffi::COLOR_ATTACHMENT0, ffi::TEXTURE_2D, tex, 0);
                    gl.GenBuffers(1, &mut buffer);
                    gl.BindBuffer(ffi::PIXEL_PACK_BUFFER, buffer);
                    gl.BufferData(ffi::PIXEL_PACK_BUFFER, bytes(half) as isize, std::ptr::null(), ffi::STREAM_READ);
                    gl.ReadBuffer(ffi::COLOR_ATTACHMENT0);
                    gl.ReadPixels(0, 0, half.w, half.h, ffi::RGBA, ffi::UNSIGNED_BYTE, std::ptr::null_mut());
                    gl.BindBuffer(ffi::PIXEL_PACK_BUFFER, 0);
                    gl.BindFramebuffer(ffi::FRAMEBUFFER, 0);
                    gl.DeleteFramebuffers(1, &frame);
                }
                buffer
            })?)
        }
    };
    // SAFETY: the context is current.
    r.with_context(|gl| unsafe { gl.Flush() })?;
    Ok((small, asked))
}

fn bytes(size: Size<i32, Buffer>) -> usize {
    size.w as usize * size.h as usize * 4
}

/// Waits until the card is done with it, and has it in memory of ours.
fn fetch(r: &mut GlesRenderer, asked: Asked, half: Size<i32, Buffer>) -> Fails<Vec<u8>> {
    match asked {
        Asked::Librarys(mapping) => Ok(r.map_texture(&mapping)?.to_vec()),
        Asked::ForReading(buffer) => r
            .with_context(|gl| {
                // SAFETY: the context is current; the buffer is ours, of that length, and mapped until after the copy.
                unsafe {
                    gl.BindBuffer(ffi::PIXEL_PACK_BUFFER, buffer);
                    let at = gl.MapBufferRange(ffi::PIXEL_PACK_BUFFER, 0, bytes(half) as isize, ffi::MAP_READ_BIT);
                    let got = (!at.is_null()).then(|| std::slice::from_raw_parts(at as *const u8, bytes(half)).to_vec());
                    gl.UnmapBuffer(ffi::PIXEL_PACK_BUFFER);
                    gl.BindBuffer(ffi::PIXEL_PACK_BUFFER, 0);
                    gl.DeleteBuffers(1, &buffer);
                    got
                }
            })?
            .ok_or_else(|| "the memory could not be mapped".into()),
    }
}

#[derive(Default, Clone, Copy)]
struct Copied {
    /// Until the card had all of the work.
    asked: f64,
    /// Until the first was in our memory.
    first: f64,
    all: f64,
}

/// `each` has every picture as it comes.
fn copy(r: &mut GlesRenderer, windows: &[GlesTexture], half: Size<i32, Buffer>, order: Order, memory: Memory, mut each: impl FnMut(usize, Vec<u8>)) -> Fails<Copied> {
    let from = Instant::now();
    let mut t = Copied::default();
    match order {
        Order::AllAtOnce => {
            let all = windows.iter().map(|w| ask(r, w, half, memory)).collect::<Fails<Vec<_>>>()?;
            t.asked = ms(from);
            for (n, (_small, asked)) in all.into_iter().enumerate() {
                each(n, fetch(r, asked, half)?);
                if n == 0 {
                    t.first = ms(from);
                }
            }
        }
        Order::OneAfterTheOther => {
            for (n, w) in windows.iter().enumerate() {
                let (_small, asked) = ask(r, w, half, memory)?;
                each(n, fetch(r, asked, half)?);
                if n == 0 {
                    t.first = ms(from);
                }
            }
        }
    }
    t.all = ms(from);
    Ok(t)
}

fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1000.0
}

// ------------------------------------------------------------------ the files

/// A folder of our own in the person's cache folder, gone at the end.
struct Folder(PathBuf);
impl Folder {
    fn new(within: &Path) -> Fails<Folder> {
        let dir = within.join(format!("rouge-picture-cost-{}", std::process::id()));
        fs::create_dir_all(within)?;
        fs::create_dir(&dir)?;
        Ok(Folder(dir))
    }

    fn write(&self, n: usize, data: &[u8]) -> std::io::Result<File> {
        let mut file = File::create_new(self.0.join(n.to_string()))?;
        file.write_all(data)?;
        Ok(file)
    }

    fn sync(&self) -> std::io::Result<()> {
        File::open(&self.0)?.sync_all()
    }

    /// Empty again, and nothing of the round before left to be written.
    fn settle(&self) -> std::io::Result<()> {
        for entry in fs::read_dir(&self.0)? {
            fs::remove_file(entry?.path())?;
        }
        let dir = File::open(&self.0)?;
        // SAFETY: the descriptor is open.
        unsafe { libc::syncfs(dir.as_raw_fd()) };
        Ok(())
    }

    fn kind(&self) -> String {
        let path = std::ffi::CString::new(self.0.as_os_str().as_encoded_bytes()).unwrap_or_default();
        // SAFETY: the path ends in a zero, and the struct is ours to be written.
        let kind = unsafe {
            let mut s: libc::statfs = std::mem::zeroed();
            if libc::statfs(path.as_ptr(), &mut s) == 0 { s.f_type as u64 & 0xffff_ffff } else { 0 }
        };
        match kind {
            0x9123_683e => "btrfs".into(),
            0xef53 => "ext4".into(),
            0x5846_5342 => "xfs".into(),
            0x0102_1994 => "MEMORY (tmpfs): the writing says nothing here".into(),
            0x794c_7630 => "overlay".into(),
            other => format!("{other:#x}"),
        }
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = self.settle();
        let _ = fs::remove_dir(&self.0);
    }
}

// ------------------------------------------------------------------ the rounds

/// The first round, the middle one and the worst.
fn tell(what: &str, mut all: Vec<f64>) {
    let first = all.first().copied().unwrap_or_default();
    all.sort_by(f64::total_cmp);
    println!("{what:<52}{first:8.1}{:8.1}{:8.1}", all[all.len() / 2], all[all.len() - 1]);
}

fn pack(px: &[u8]) -> Vec<u8> {
    zstd::bulk::compress(px, 1).expect("packed")
}

fn on_threads<T: Sync, U: Send>(items: &[T], threads: usize, does: impl Fn(usize, &T) -> U + Sync) -> Vec<U> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    thread::scope(|s| {
        let works = || {
            let mut got = vec![];
            loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(item) = items.get(n) else { return got };
                got.push((n, does(n, item)));
            }
        };
        let all: Vec<_> = (0..threads).map(|_| s.spawn(works)).collect();
        let mut got: Vec<_> = all.into_iter().flat_map(|t| t.join().expect("a thread")).collect();
        got.sort_by_key(|(n, _)| *n);
        got.into_iter().map(|(_, v)| v).collect()
    })
}

/// As it would be built: this thread draws and fetches, the others pack and write. When this
/// thread was free again, and when all was there.
fn whole(r: &mut GlesRenderer, windows: &[GlesTexture], half: Size<i32, Buffer>, folder: &Folder, is_synced: bool) -> Fails<(f64, f64)> {
    let from = Instant::now();
    let (gives, takes) = mpsc::channel::<(usize, Vec<u8>)>();
    let takes = std::sync::Mutex::new(takes);
    let free = thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                loop {
                    let next = takes.lock().expect("no thread panics").recv();
                    let Ok((n, px)) = next else { return };
                    let file = folder.write(n, &pack(&px)).expect("written");
                    if is_synced {
                        file.sync_all().expect("synced");
                    }
                }
            });
        }
        let done = copy(r, windows, half, Order::AllAtOnce, Memory::ForReading, |n, px| _ = gives.send((n, px)));
        drop(gives);
        done.map(|_| ms(from))
    })?;
    if is_synced {
        folder.sync()?;
    }
    Ok((free, ms(from)))
}

/// zstd beside what the compositor has already: how long, how large, and back again.
fn packers(w: usize, h: usize, rounds: usize) {
    let png = |px: &[u8], how: png::Compression, filter: png::Filter| {
        let mut out = vec![];
        let mut enc = png::Encoder::new(&mut out, w as u32 / 2, h as u32 / 2);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(how);
        enc.set_filter(filter);
        let mut writer = enc.write_header().expect("a head");
        writer.write_image_data(px).expect("packed");
        writer.finish().expect("packed");
        out
    };
    let unpng = |data: &[u8]| {
        let mut reader = png::Decoder::new(std::io::Cursor::new(data)).read_info().expect("a head");
        let mut px = vec![0; reader.output_buffer_size().expect("a size")];
        reader.next_frame(&mut px).expect("unpacked");
        px
    };
    for shows in [Shows::Text, Shows::Photo] {
        println!("\n{:<52}{:>8}{:>8}{:>8}", if shows == Shows::Text { "== a window of text (ms)" } else { "== of a photograph (ms)" }, "first", "middle", "worst");
        let all = content(shows, 1, w, h);
        // Half, by the mean of four, as the card does it.
        let half: Vec<u8> = (0..h / 2 * (w / 2) * 4)
            .map(|i| {
                let (x, y, c) = (i / 4 % (w / 2), i / 4 / (w / 2), i % 4);
                let at = |dx, dy| u32::from(all[((y * 2 + dy) * w + x * 2 + dx) * 4 + c]);
                ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8
            })
            .collect();
        let ways: [(&str, &dyn Fn(&[u8]) -> Vec<u8>, &dyn Fn(&[u8]) -> Vec<u8>); 5] = [
            ("zstd 1", &|px| pack(px), &|data| zstd::bulk::decompress(data, w * h).expect("unpacked")),
            ("PNG, fastest, no filter", &|px| png(px, png::Compression::Fastest, png::Filter::NoFilter), &unpng),
            ("PNG, fastest, up", &|px| png(px, png::Compression::Fastest, png::Filter::Up), &unpng),
            ("PNG, fast, up", &|px| png(px, png::Compression::Fast, png::Filter::Up), &unpng),
            ("PNG, fast, by itself", &|px| png(px, png::Compression::Fast, png::Filter::Adaptive), &unpng),
        ];
        for (what, packs, unpacks) in ways {
            let (mut there, mut back, mut data) = (vec![], vec![], vec![]);
            for _ in 0..rounds {
                let from = Instant::now();
                data = packs(&half);
                there.push(ms(from));
                let from = Instant::now();
                let px = unpacks(&data);
                back.push(ms(from));
                assert!(px == half, "{what}: another picture");
            }
            tell(&format!("{what}: {:.2} MB", data.len() as f64 / 1e6), there);
            tell("    back", back);
        }
    }
}

fn renderer() -> Fails<(GlesRenderer, bool)> {
    let card = EGLDevice::enumerate()?.find(|d| !d.is_software());
    let is_card = card.is_some();
    let device = card.or_else(|| EGLDevice::enumerate().ok()?.next()).ok_or("no way to draw")?;
    // SAFETY: the display is used by this program alone.
    let display = unsafe { EGLDisplay::new(device) }?;
    let context = EGLContext::new(&display)?;
    // As the compositor's own (backend.rs, `gles_renderer`).
    // SAFETY: the context is current on no other thread.
    let mut r = unsafe {
        let all = GlesRenderer::supported_capabilities(&context)?;
        GlesRenderer::with_capabilities(context, all.into_iter().filter(|c| !matches!(c, Capability::Fencing)))?
    };
    r.downscale_filter(TextureFilter::Linear)?;
    Ok((r, is_card))
}

fn main() -> Fails<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let rounds: usize = arg("--rounds").map_or(Ok(5), |v| v.parse())?;
    let rest = Duration::from_millis(arg("--rest").map_or(Ok(700), |v| v.parse())?);
    let mut counts: Vec<usize> = arg("--counts").unwrap_or("1,5,20".into()).split(',').map(str::parse).collect::<Result<_, _>>()?;
    let (w, h) = arg("--size").unwrap_or("2976x1956".into()).split_once('x').map(|(w, h)| Ok::<_, std::num::ParseIntError>((w.parse::<i32>()?, h.parse::<i32>()?))).ok_or("--size WxH")??;
    if args.iter().any(|a| a == "--packers") {
        packers(w as usize, h as usize, 15);
        return Ok(());
    }
    let cache = arg("--folder").map(PathBuf::from).or_else(|| std::env::var_os("XDG_CACHE_HOME").map(Into::into));
    let cache = cache.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".cache"))).ok_or("no folder to write in")?;
    let folder = Folder::new(&cache)?;
    let (mut r, is_card) = renderer()?;

    let read = |path: &str, key: &str| fs::read_to_string(path).ok().and_then(|t| Some(t.lines().find(|l| l.starts_with(key))?.split_once(':')?.1.trim().to_string()));
    let room = read("/proc/meminfo", "MemAvailable").and_then(|v| v.split(' ').next()?.parse::<u64>().ok()).unwrap_or(0) / 1024;
    let name = r.with_context(|gl| {
        // SAFETY: the context is current, and the string is the driver's own.
        unsafe { std::ffi::CStr::from_ptr(gl.GetString(ffi::RENDERER) as *const _).to_string_lossy().into_owned() }
    })?;
    println!("the card: {name}{}", if is_card { "" } else { "  (NO CARD: the processor draws, so the copy says nothing here)" });
    println!("the processor: {}, {} at once; memory free: {room} MB", read("/proc/cpuinfo", "model name").unwrap_or("not told".into()), thread::available_parallelism()?);
    println!("the disk: {}", folder.kind());
    println!("windows of {w} by {h}, kept at half; {rounds} rounds each, after {} ms of rest", rest.as_millis());
    // The windows, their halves, and the copies, with as much again to spare.
    let needs = |n: usize| (n * bytes((w, h).into()) * 4 / 1_000_000) as u64;
    counts.retain(|n| {
        let fits = needs(*n) < room;
        if !fits {
            println!("{n} WINDOWS ARE LEFT OUT: too little memory is free");
        }
        fits
    });

    let half: Size<i32, Buffer> = (w / 2, h / 2).into();
    for shows in [Shows::Text, Shows::Photo] {
        let what = if shows == Shows::Text { "text" } else { "photographs, the worst case" };
        // Fewer of what writes much.
        let rounds = if shows == Shows::Text { rounds } else { rounds.min(3) };
        for &count in &counts {
            let mut windows = vec![];
            for n in 0..count {
                let px = content(shows, n as u64, w as usize, h as usize);
                let sent = r.import_memory(&px, Fourcc::Abgr8888, (w, h).into(), false)?;
                // Drawn by the card, as an app's picture is.
                let mut window = Offscreen::<GlesTexture>::create_buffer(&mut r, Fourcc::Abgr8888, (w, h).into())?;
                {
                    let mut target = r.bind(&mut window)?;
                    let size: Size<i32, Physical> = (w, h).into();
                    let mut frame = r.render(&mut target, size, Transform::Normal)?;
                    let all = Rectangle::from_size(size);
                    frame.render_texture_from_to(&sent, Rectangle::from_size((f64::from(w), f64::from(h)).into()), all, &[all], &[], Transform::Normal, 1.0, None, &[])?;
                    let _ = frame.finish()?;
                }
                windows.push(window);
            }
            // SAFETY: the context is current.
            r.with_context(|gl| unsafe { gl.Finish() })?;
            println!("\n{:<52}{:>8}{:>8}{:>8}", format!("== {count} window{} of {what} (ms)", if count == 1 { "" } else { "s" }), "first", "middle", "worst");

            // The copy says the same whatever is shown, so once.
            let mut px: Vec<Vec<u8>> = vec![];
            copy(&mut r, &windows, half, Order::OneAfterTheOther, Memory::Librarys, |_, p| px.push(p))?;
            if px.windows(2).any(|two| two[0] == two[1]) || px.iter().any(|p| p.iter().all(|v| *v == p[0])) {
                return Err("the pictures are not those of the windows".into());
            }
            if shows == Shows::Text {
                for (memory, whose) in [(Memory::Librarys, "the library's memory"), (Memory::ForReading, "memory for reading")] {
                    for (order, how) in [(Order::AllAtOnce, "all at once"), (Order::OneAfterTheOther, "one after the other")] {
                        let mut all = vec![];
                        for _ in 0..rounds {
                            thread::sleep(rest);
                            let mut is_same = true;
                            let mut got = Vec::with_capacity(count);
                            all.push(copy(&mut r, &windows, half, order, memory, |_, p| got.push(p))?);
                            is_same &= got == px;
                            if !is_same {
                                return Err(format!("{whose}, {how}: another picture than before").into());
                            }
                        }
                        tell(&format!("copy, {how}, {whose}"), all.iter().map(|t| t.all).collect());
                        if order == Order::AllAtOnce {
                            tell("    handed to the card", all.iter().map(|t| t.asked).collect());
                            tell("    the first one here", all.iter().map(|t| t.first).collect());
                        }
                    }
                }
            }

            let mut packed = vec![];
            for threads in [1, THREADS] {
                let mut all = vec![];
                for _ in 0..rounds {
                    thread::sleep(rest / 4);
                    let from = Instant::now();
                    packed = on_threads(&px, threads, |_, p| pack(p));
                    all.push(ms(from));
                }
                tell(&format!("pack, {threads} thread{}", if threads == 1 { "" } else { "s" }), all);
            }
            println!("    in all {:.1} MB, from {:.0} MB", packed.iter().map(Vec::len).sum::<usize>() as f64 / 1e6, (count * bytes(half)) as f64 / 1e6);

            let one: Vec<u8> = packed.concat();
            for (what, parts) in [("a file each", packed.iter().map(Vec::as_slice).collect::<Vec<_>>()), ("one file for all", vec![one.as_slice()])] {
                let (mut writes, mut syncs) = (vec![], vec![]);
                for _ in 0..rounds {
                    folder.settle()?;
                    thread::sleep(rest / 4);
                    let from = Instant::now();
                    let files = parts.iter().enumerate().map(|(n, p)| folder.write(n, p)).collect::<Result<Vec<_>, _>>()?;
                    writes.push(ms(from));
                    let from = Instant::now();
                    for file in &files {
                        file.sync_all()?;
                    }
                    folder.sync()?;
                    syncs.push(ms(from));
                }
                tell(&format!("write, {what}"), writes);
                tell("    its sync", syncs);
            }

            for (is_synced, how) in [(true, "with its sync"), (false, "without a sync")] {
                let (mut frees, mut alls) = (vec![], vec![]);
                for _ in 0..rounds {
                    folder.settle()?;
                    thread::sleep(rest);
                    let (free, all) = whole(&mut r, &windows, half, &folder, is_synced)?;
                    frees.push(free);
                    alls.push(all);
                }
                tell(&format!("ALL OF IT, {how}"), alls);
                tell("    the desktop's thread is free after", frees);
            }
        }
    }
    println!("\nTHE END");
    Ok(())
}
