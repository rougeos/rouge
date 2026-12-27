//! For the behaviour checks' build only (the `test-hooks` feature): a producer for a surface
//! element, with no engine behind it. It paints one color at the size it is told, and says each
//! size on standard error. One with a list has a second picture over the first, which sticks out by
//! 20 points on each side.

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
}

impl Painter {
    fn paint(&self, hold: &dyn SurfaceHold, layer: Layer, size: SurfaceSize, bgra: [u8; 4]) {
        let (width, height) = size.pixels();
        let data = bgra.repeat(width as usize * height as usize);
        hold.present(layer, Frame { handle: FrameHandle::Bgra { data: &data, stride: width * 4 }, width, height, alpha: Alpha::Opaque }, None);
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
        self.paint(&**hold, Layer::Main, size, self.bgra);
        if let Some(list) = self.list {
            let larger = SurfaceSize { width: size.width + 40.0, height: size.height + 40.0, ..size };
            hold.popup(Some([-20.0, -20.0, larger.width, larger.height]));
            self.paint(&**hold, Layer::Popup, larger, list);
        }
    }

    fn input(&self, _input: Input) {}
}

/// Attaches the producer to the surface `source`, for as long as the process runs. `color` and `list`
/// are 0xRRGGBB.
#[napi]
pub fn test_surface(source: String, color: u32, list: Option<u32>) -> Result<()> {
    let host = crate::backend().surface(&source).map_err(Error::from_reason)?;
    let painter = Arc::new(Painter { source, hold: OnceLock::new(), bgra: bgra(color), list: list.map(bgra) });
    let _ = painter.hold.set(host.clone().attach(painter.clone()));
    if let Some(size) = host.size() {
        painter.resized(size);
    }
    Ok(())
}
