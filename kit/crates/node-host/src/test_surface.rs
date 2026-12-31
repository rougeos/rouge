//! For the behaviour checks' build only (the `test-hooks` feature): a producer for a surface
//! element, with no engine behind it. It paints one color at the size it is told, and says each
//! size on standard error. One with a list has a second picture over the first, which sticks out by
//! 20 points on each side.
//!
//! `told` says each input it gets on standard error.
//!
//! Two do what a producer may, and an engine in order does not:
//! - `refused` goes on with pictures that no graphics card takes;
//! - `late` gives up the keyboard when it has just lost it.

use std::sync::{Arc, OnceLock};

use kit_core::backend::Backend;
use kit_core::surface::{Alpha, Frame, FrameHandle, Input, Layer, SurfaceClient, SurfaceHold, SurfaceSize};
use napi::bindgen_prelude::*;
use napi_derive::napi;

struct Painter {
    source: String,
    hold: OnceLock<Arc<dyn SurfaceHold>>,
    bgra: [u8; 4],
    list: Option<[u8; 4]>,
    habit: Option<String>,
}

impl Painter {
    fn has(&self, habit: &str) -> bool {
        self.habit.as_deref() == Some(habit)
    }

    fn paint(&self, hold: &dyn SurfaceHold, layer: Layer, size: SurfaceSize, bgra: [u8; 4]) {
        let (width, height) = size.pixels();
        let data = bgra.repeat(width as usize * height as usize);
        hold.present(layer, Frame { handle: FrameHandle::Bgra { data: &data, stride: width * 4 }, width, height, alpha: Alpha::Opaque, form: Default::default() }, None);
    }
}

fn bgra(color: u32) -> [u8; 4] {
    let [b, g, r, _] = color.to_le_bytes();
    [b, g, r, 0xff]
}

impl SurfaceClient for Painter {
    fn resized(&self, size: SurfaceSize) {
        // Told again once it has its hold.
        let Some(hold) = self.hold.get() else { return };
        eprintln!("kit: test surface {} told {} by {} at {}", self.source, size.width, size.height, size.scale);
        #[cfg(target_os = "linux")]
        if self.has("refused") {
            return refused(hold.clone(), size);
        }
        self.paint(&**hold, Layer::Main, size, self.bgra);
        if let Some(list) = self.list {
            let larger = SurfaceSize { width: size.width + 40.0, height: size.height + 40.0, ..size };
            hold.popup(Some([-20.0, -20.0, larger.width, larger.height]));
            self.paint(&**hold, Layer::Popup, larger, list);
        }
    }

    fn input(&self, input: Input) {
        if self.has("told") {
            let said = match &input {
                Input::Button { button, down, clicks, .. } => format!("{} {button:?} {clicks}", if *down { "down" } else { "up" }),
                Input::PointerMove { .. } => "move".into(),
                Input::Wheel { .. } => "wheel".into(),
                Input::Focus { on } => format!("focus {on}"),
                _ => "other".into(),
            };
            eprintln!("kit: test surface {} got {said}", self.source);
        }
        if let (true, Input::Focus { on: false }, Some(hold)) = (self.has("late"), input, self.hold.get()) {
            hold.focus_next(true);
        }
    }
}

/// Ten pictures in memory that are said to be a graphics card's, slowly enough for each to be drawn.
#[cfg(target_os = "linux")]
fn refused(hold: Arc<dyn SurfaceHold>, size: SurfaceSize) {
    use std::os::fd::{AsRawFd, FromRawFd};
    std::thread::spawn(move || {
        let (width, height) = size.pixels();
        for _ in 0..10 {
            // SAFETY: a new block of memory, taken over at once.
            let memory = unsafe { std::fs::File::from_raw_fd(libc::memfd_create(c"refused".as_ptr(), libc::MFD_CLOEXEC)) };
            memory.set_len(u64::from(width) * 4 * u64::from(height)).expect("memory");
            let planes = [kit_core::surface::DmabufPlane { fd: memory.as_raw_fd(), offset: 0, stride: width * 4 }];
            // DRM_FORMAT_ARGB8888, in an order of its pixels that nobody makes: a card in software takes plain rows
            // from any memory.
            let handle = FrameHandle::Dmabuf { fourcc: 0x3432_5241, modifier: 0x7f00_0000_0000_0001, planes: &planes };
            hold.present(Layer::Main, Frame { handle, width, height, alpha: Alpha::Opaque, form: Default::default() }, None);
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        eprintln!("kit: test surface went on with ten that are refused");
    });
}

/// Attaches the producer to the surface `source`, for as long as the process runs. `color` and `list`
/// are 0xRRGGBB, and `habit` is one of those above.
#[napi]
pub fn test_surface(source: String, color: u32, list: Option<u32>, habit: Option<String>) -> Result<()> {
    let host = crate::backend().surface(&source).map_err(Error::from_reason)?;
    let painter = Arc::new(Painter { source, hold: OnceLock::new(), bgra: bgra(color), list: list.map(bgra), habit });
    let _ = painter.hold.set(host.clone().attach(painter.clone()));
    if let Some(size) = host.size() {
        painter.resized(size);
    }
    Ok(())
}
