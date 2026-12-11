//! Step 7: a layer-shell panel anchored to the bottom edge, drawn with GPUI.
use std::time::Duration;

use gpui::{
    App, Bounds, Context, FontWeight, Window, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, div, layer_shell::*,
    point, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;

struct Panel {
    clicks: u32,
}

impl Panel {
    fn new(cx: &mut Context<Self>) -> Self {
        // A clock: re-render once a second (GPUI has no timers on views; a spawned loop notifies).
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        Panel { clicks: 0 }
    }
}

impl Render for Panel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let clock = format!("{:02}:{:02}:{:02}", (secs / 3600) % 24, (secs / 60) % 60, secs % 60);
        let apps = ["Files", "Tasks", "Terminal", "Agents", "Settings"];
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family("Noto Sans")
            .child(
                div()
                    .h(px(56.))
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(18.))
                    .bg(rgba(0x18181bd9))
                    .border_1()
                    .border_color(rgba(0xffffff22))
                    .shadow_lg()
                    .text_color(rgb(0xfafafa))
                    .children(apps.iter().enumerate().map(|(i, name)| {
                        div()
                            .id(("dock", i))
                            .accessibility_id(format!("panel.app.{}", name.to_lowercase()))
                            .role(gpui::Role::Button)
                            .aria_label(*name)
                            .px_3()
                            .py_2()
                            .rounded(px(12.))
                            .hover(|s| s.bg(rgba(0xffffff26)))
                            .cursor_pointer()
                            .child(*name)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clicks += 1;
                                cx.notify();
                            }))
                    }))
                    .child(div().w(px(1.)).h(px(28.)).bg(rgba(0xffffff33)))
                    .child(div().px_2().font_weight(FontWeight::SEMIBOLD).child(clock))
                    .child(div().text_xs().text_color(rgb(0xa1a1aa)).child(format!("{} clicks", self.clicks))),
            )
    }
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    application().run(|cx: &mut App| {
        cx.open_window(
            WindowOptions {
                titlebar: None,
                window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.), px(0.)), size: size(px(0.), px(80.)) })),
                app_id: Some("gpui-spike-panel".to_string()),
                window_background: WindowBackgroundAppearance::Transparent,
                kind: WindowKind::LayerShell(LayerShellOptions {
                    namespace: "gpui-spike-panel".to_string(),
                    layer: Layer::Top,
                    anchor: Anchor::LEFT | Anchor::RIGHT | Anchor::BOTTOM,
                    exclusive_zone: Some(px(80.)),
                    keyboard_interactivity: KeyboardInteractivity::None,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(Panel::new),
        )
        .detach_and_log_err(cx);
    });
}
