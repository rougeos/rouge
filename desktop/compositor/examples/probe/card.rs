//! `card` and `draws` (the speed trial, test/pack): the window's picture drawn by OpenGL ES into
//! buffers made on the card and handed over as linux-dmabuf, as an app's is. Shared memory, which
//! the probe's other pictures use, is copied by the compositor in its pass; this is not.
//!
//! There is no way back to shared memory here: what cannot be had is said, and nothing is drawn.

use std::{
    io::Write,
    os::{fd::AsFd, unix::fs::FileExt},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::{
            Allocator, Buffer, Fourcc, Modifier,
            dmabuf::{AsDmabuf, Dmabuf},
            gbm::{GbmAllocator, GbmBuffer, GbmBufferFlags, GbmDevice},
        },
        drm::DrmNode,
        egl::{EGLContext, EGLDisplay},
        renderer::{
            Bind, Color32F, Frame, Renderer,
            gles::{GlesRenderer, ffi},
        },
    },
    utils::{Rectangle, Size, Transform},
};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop, protocol::wl_buffer::WlBuffer};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::{self, ZwpLinuxBufferParamsV1},
    zwp_linux_dmabuf_feedback_v1::{self, ZwpLinuxDmabufFeedbackV1},
    zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};

use super::{Ctx, State, Win};

/// What the compositor's linux-dmabuf feedback says.
#[derive(Default)]
struct Feedback {
    device: u64,
    /// (format, modifier) by the table's index.
    table: Vec<(u32, u64)>,
    tranches: Vec<Vec<usize>>,
    done: bool,
}

impl Dispatch<ZwpLinuxDmabufFeedbackV1, Arc<Mutex<Feedback>>> for State {
    fn event(_: &mut Self, _: &ZwpLinuxDmabufFeedbackV1, event: zwp_linux_dmabuf_feedback_v1::Event, told: &Arc<Mutex<Feedback>>, _: &Connection, _: &QueueHandle<Self>) {
        use zwp_linux_dmabuf_feedback_v1::Event;
        let mut told = told.lock().unwrap();
        match event {
            Event::FormatTable { fd, size } => {
                let mut bytes = vec![0; size as usize];
                std::fs::File::from(fd).read_exact_at(&mut bytes, 0).expect("the format table");
                told.table = bytes
                    .as_chunks::<16>()
                    .0
                    .iter()
                    .map(|e| (u32::from_ne_bytes(e[..4].try_into().unwrap()), u64::from_ne_bytes(e[8..].try_into().unwrap())))
                    .collect();
            }
            Event::MainDevice { device } => told.device = u64::from_ne_bytes(device.try_into().expect("a device number")),
            Event::TrancheFormats { indices } => told.tranches.push(indices.as_chunks::<2>().0.iter().map(|i| usize::from(u16::from_ne_bytes(*i))).collect()),
            Event::Done => told.done = true,
            _ => {}
        }
    }
}

delegate_noop!(State: ignore ZwpLinuxDmabufV1);
delegate_noop!(State: ignore ZwpLinuxBufferParamsV1);

/// The card opened for drawing: kept for the client's life.
pub struct Card {
    dmabuf: ZwpLinuxDmabufV1,
    allocator: GbmAllocator<std::fs::File>,
    renderer: GlesRenderer,
    fourcc: Fourcc,
    modifiers: Vec<Modifier>,
    has_timer: bool,
    /// The window's pictures: made at the first `draws`, drawn by turns.
    pictures: Vec<(GbmBuffer, Dmabuf, WlBuffer)>,
    drawn: usize,
}

impl Card {
    /// The device, format and layouts that the feedback offers, and OpenGL ES on that device.
    pub fn open(cx: &mut Ctx) -> Result<(Card, String), String> {
        let dmabuf: ZwpLinuxDmabufV1 = cx.globals.bind(&cx.qh, 4..=4, ()).map_err(|e| format!("no linux-dmabuf with feedback is offered ({e})"))?;
        let told = Arc::new(Mutex::new(Feedback::default()));
        let feedback = dmabuf.get_default_feedback(&cx.qh, told.clone());
        cx.queue.roundtrip(&mut cx.state).map_err(|e| e.to_string())?;
        feedback.destroy();
        let told = told.lock().unwrap();
        if !told.done {
            return Err("the feedback did not end".into());
        }
        // An app's window has alpha (its rounded corners); without it, none.
        let (fourcc, modifiers) = [Fourcc::Argb8888, Fourcc::Xrgb8888]
            .into_iter()
            .find_map(|code| {
                told.tranches.iter().find_map(|tranche| {
                    let modifiers: Vec<Modifier> =
                        tranche.iter().filter_map(|i| told.table.get(*i)).filter(|(f, _)| *f == code as u32).map(|(_, m)| Modifier::from(*m)).collect();
                    (!modifiers.is_empty()).then_some((code, modifiers))
                })
            })
            .ok_or("neither ARGB8888 nor XRGB8888 is offered")?;
        let node = DrmNode::from_dev_id(told.device).map_err(|e| format!("the feedback's device: {e}"))?;
        let path = node.dev_path().ok_or("the feedback's device has no node here")?;
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let second = file.try_clone().map_err(|e| e.to_string())?;
        let device = GbmDevice::new(file).map_err(|e| format!("GBM: {e}"))?;
        // SAFETY: the device is this process's own, and the display lives no longer than it.
        let display = unsafe { EGLDisplay::new(device) }.map_err(|e| format!("EGL: {e}"))?;
        let context = EGLContext::new(&display).map_err(|e| format!("EGL: {e}"))?;
        // SAFETY: a context of our own, current on no other thread.
        let mut renderer = unsafe { GlesRenderer::new(context) }.map_err(|e| format!("OpenGL ES: {e}"))?;
        let (name, has_timer) = renderer
            .with_context(|gl| {
                // SAFETY: GL gives a string of its own, ended by a zero, or null.
                let text = |what| unsafe {
                    let p = gl.GetString(what);
                    if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr(p.cast()).to_string_lossy().into_owned() }
                };
                (text(ffi::RENDERER), text(ffi::EXTENSIONS).contains("GL_EXT_disjoint_timer_query"))
            })
            .map_err(|e| e.to_string())?;
        let device = GbmDevice::new(second).map_err(|e| format!("GBM: {e}"))?;
        let allocator = GbmAllocator::new(device, GbmBufferFlags::RENDERING);
        let said = format!("{fourcc} on \"{name}\", {} layouts offered, its own timer {}", modifiers.len(), if has_timer { "yes" } else { "no" });
        Ok((Card { dmabuf, allocator, renderer, fourcc, modifiers, has_timer, pictures: Vec::new(), drawn: 0 }, said))
    }

    /// The window drawn `frames` times, each when the last one's callback came, at the scale the
    /// screen asks of it. The `glass` points at its left are see-through. `log` gets a line a frame: when it was committed (CLOCK_MONOTONIC, ns)
    /// and what the card took to draw it (ns, -1: not told);
    /// and, when the buffers are made, a line that says their size, format and layout.
    pub fn draws(&mut self, cx: &mut Ctx, win: &Win, frames: u32, log: &str, glass: i32) -> Result<String, String> {
        let scale = cx.state.told_each.get(&win.surface.id()).copied().unwrap_or(1).max(1);
        let (w, h) = (win.w * scale, win.h * scale);
        let mut log = std::fs::OpenOptions::new().create(true).append(true).open(log).map_err(|e| e.to_string())?;
        if self.pictures.first().is_none_or(|(b, ..)| b.size() != Size::from((w, h))) {
            self.pictures.clear();
            // Three, as an app has: one shown, one waiting, one drawn.
            for _ in 0..3 {
                let buffer = self.allocator.create_buffer(w as u32, h as u32, self.fourcc, &self.modifiers).map_err(|e| format!("a buffer of {w}x{h}: {e}"))?;
                let dmabuf = buffer.export().map_err(|e| format!("export: {e}"))?;
                let params = self.dmabuf.create_params(&cx.qh, ());
                let modifier = u64::from(dmabuf.format().modifier);
                if self.pictures.is_empty() {
                    // Said before the compositor has them: what it had, if it ends on them.
                    writeln!(log, "buffers of {w}x{h} {} layout {modifier:#x}", self.fourcc).map_err(|e| e.to_string())?;
                }
                for (i, ((fd, offset), stride)) in dmabuf.handles().zip(dmabuf.offsets()).zip(dmabuf.strides()).enumerate() {
                    params.add(fd.as_fd(), i as u32, offset, stride, (modifier >> 32) as u32, modifier as u32);
                }
                let wl = params.create_immed(w, h, self.fourcc as u32, zwp_linux_buffer_params_v1::Flags::empty(), &cx.qh, ());
                params.destroy();
                self.pictures.push((buffer, dmabuf, wl));
            }
            cx.queue.roundtrip(&mut cx.state).map_err(|e| format!("the compositor refused the buffers: {e}"))?;
        }
        let mut queries = [0u32; 4];
        if self.has_timer {
            // SAFETY: room for the four names asked for.
            self.renderer.with_context(|gl| unsafe { gl.GenQueriesEXT(4, queries.as_mut_ptr()) }).map_err(|e| e.to_string())?;
        }
        // The commits whose card time is still to be read, by the query's place.
        let mut waiting: [Option<u128>; 4] = [None; 4];
        let start = Instant::now();
        for frame in 0..frames {
            let slot = frame as usize % 4;
            self.told(&mut log, &mut waiting[slot], queries[slot])?;
            let before = cx.state.done;
            self.drawn += 1;
            let (_, dmabuf, wl) = &mut self.pictures[self.drawn % 3];
            if self.has_timer {
                // SAFETY: the query is ours and no other is running.
                self.renderer.with_context(|gl| unsafe { gl.BeginQueryEXT(ffi::TIME_ELAPSED_EXT, queries[slot]) }).map_err(|e| e.to_string())?;
            }
            {
                let whole = Rectangle::from_size((w, h).into());
                let [_, r, g, b] = win.rgb.to_be_bytes().map(|c| f32::from(c) / 255.0);
                let mut target = self.renderer.bind(dmabuf).map_err(|e| format!("drawing into the buffer: {e}"))?;
                let mut drawing = self.renderer.render(&mut target, whole.size, Transform::Normal).map_err(|e| e.to_string())?;
                let left = (glass * scale).min(w);
                let content = Rectangle::new((left, 0).into(), (w - left, h).into());
                drawing.draw_solid(content, &[Rectangle::from_size(content.size)], Color32F::new(r, g, b, 1.0)).map_err(|e| e.to_string())?;
                if left > 0 {
                    // Put there, not blended over the last picture's: colors by their alpha.
                    drawing.clear(Color32F::new(r * 0.6, g * 0.6, b * 0.6, 0.6), &[Rectangle::from_size((left, h).into())]).map_err(|e| e.to_string())?;
                }
                // Something that moves, so that no frame is the one before.
                let bar = Rectangle::new((left + (frame as i32 * 8) % (w - left - 16).max(1), 0).into(), (16, h).into());
                drawing.draw_solid(bar, &[Rectangle::from_size(bar.size)], Color32F::new(1.0, 1.0, 1.0, 1.0)).map_err(|e| e.to_string())?;
                if self.has_timer {
                    // Ended before the frame is: `finish` flushes, and an end left after that
                    // would wait for the next frame's flush, and be timed up to there.
                    // SAFETY: ends the query begun above.
                    drawing.with_context(|gl| unsafe { gl.EndQueryEXT(ffi::TIME_ELAPSED_EXT) }).map_err(|e| e.to_string())?;
                }
                // Not waited for: the buffer's own fence tells the compositor, as with an app.
                let _ = drawing.finish().map_err(|e| e.to_string())?;
            }
            win.surface.set_buffer_scale(scale);
            win.surface.attach(Some(wl), 0, 0);
            win.surface.damage_buffer(0, 0, w, h);
            win.surface.frame(&cx.qh, ());
            win.surface.commit();
            waiting[slot] = Some(monotonic_ns());
            let end = Instant::now() + Duration::from_secs(5);
            while cx.state.done == before && Instant::now() < end {
                cx.dispatch_for(Duration::from_millis(2));
            }
        }
        for (waiting, query) in waiting.iter_mut().zip(queries) {
            self.told(&mut log, waiting, query)?;
        }
        if self.has_timer {
            // SAFETY: the four names made above.
            self.renderer.with_context(|gl| unsafe { gl.DeleteQueriesEXT(4, queries.as_ptr()) }).map_err(|e| e.to_string())?;
        }
        Ok(format!("ok {w}x{h} scale {scale} ms {}", start.elapsed().as_millis()))
    }

    /// The line of the commit in `waiting`, its card time read (waited for, if need be).
    fn told(&mut self, log: &mut std::fs::File, waiting: &mut Option<u128>, query: u32) -> Result<(), String> {
        let Some(at) = waiting.take() else { return Ok(()) };
        let mut ns = 0u64;
        if self.has_timer {
            // SAFETY: the query has ended; GL writes one number.
            self.renderer.with_context(|gl| unsafe { gl.GetQueryObjectui64vEXT(query, ffi::QUERY_RESULT_EXT, &mut ns) }).map_err(|e| e.to_string())?;
        }
        let ns = if self.has_timer { ns as i64 } else { -1 };
        writeln!(log, "{at} {ns}").map_err(|e| e.to_string())
    }
}

/// The clock that Python's `time.monotonic` reads.
fn monotonic_ns() -> u128 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes the one timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as u128 * 1_000_000_000 + t.tv_nsec as u128
}
