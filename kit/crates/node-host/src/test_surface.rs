//! For the behaviour checks' build only (the `test-hooks` feature): a producer for a surface
//! element, with no engine behind it. It paints one color at the size it is told, and says each
//! size on standard error.

use std::sync::Arc;

use kit_core::backend::Backend;
use kit_core::surface::{Alpha, Frame, FrameHandle, Input, Layer, SurfaceClient, SurfaceHost, SurfaceSize};
use napi::bindgen_prelude::*;
use napi_derive::napi;

struct Painter {
    source: String,
    host: Arc<dyn SurfaceHost>,
    bgra: [u8; 4],
}

impl SurfaceClient for Painter {
    fn resized(&self, size: SurfaceSize) {
        eprintln!("kit: test surface {} told {} by {} at {}", self.source, size.width, size.height, size.scale);
        let (width, height) = size.pixels();
        let data = self.bgra.repeat(width as usize * height as usize);
        self.host.present(Layer::Main, Frame { handle: FrameHandle::Bgra { data: &data, stride: width * 4 }, width, height, alpha: Alpha::Opaque }, None);
    }

    fn input(&self, _input: Input) {}
}

/// Attaches the producer to the surface `source`, for as long as the process runs. `color` is
/// 0xRRGGBB.
#[napi]
pub fn test_surface(source: String, color: u32) -> Result<()> {
    let host = crate::backend().surface(&source).map_err(Error::from_reason)?;
    let [b, g, r, _] = color.to_le_bytes();
    host.attach(Some(Arc::new(Painter { source, host: host.clone(), bgra: [b, g, r, 0xff] })));
    Ok(())
}
