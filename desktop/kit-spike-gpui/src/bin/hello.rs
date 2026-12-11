//! Step 1: a plain GPUI window with pointer and keyboard input.
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size};
use gpui_platform::application;

struct Hello {
    clicks: u32,
    renders: u32,
}

impl Render for Hello {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        eprintln!("render #{}: scale={} clicks={}", self.renders, window.scale_factor(), self.clicks);
        div()
            .id("root")
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .justify_center()
            .items_center()
            .bg(rgb(0xf4f4f5))
            .text_color(rgb(0x18181b))
            .child(format!("Hello from GPUI, scale factor {}", window.scale_factor()))
            .child(
                div()
                    .id("btn")
                    .px_4()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(0x2563eb))
                    .text_color(rgb(0xffffff))
                    .child(format!("Clicked {} times", self.clicks))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(640.), px(400.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Hello { clicks: 0, renders: 0 }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
