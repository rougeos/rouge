//! A list of GPUI's own scrolling, which prints `pos <monotonic seconds>
//! <points>` at each frame it draws (toolkits.py).

use gpui::{App, Bounds, Context, ScrollHandle, TitlebarOptions, Window, WindowBounds, WindowOptions, div, point, prelude::*, px, size};

struct List {
    scroll: ScrollHandle,
}

fn now() -> f64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `t` is a timespec for the call to fill.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9
}

impl Render for List {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        println!("pos {:.6} {:.3}", now(), -f32::from(self.scroll.offset().y));
        div()
            .id("list")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .bg(gpui::white())
            .child(div().h(px(200_000.)).children((0..40).map(|i| div().h(px(25.)).child(format!("row {i}")))))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(600.), px(500.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some("toolkit-gpui".into()), ..Default::default() }),
            ..Default::default()
        };
        // (A task in Sonora's GPUI and a result in Zed's: forgotten, either goes on.)
        std::mem::forget(cx.open_window(options, |_, cx| {
            cx.new(|_| {
                let scroll = ScrollHandle::new();
                scroll.set_offset(point(px(0.), px(-100_000.)));
                println!("ready gpui");
                List { scroll }
            })
        }));
        cx.activate(true);
    });
}
