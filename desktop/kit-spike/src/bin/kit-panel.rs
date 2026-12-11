//! Step 3: a layer-shell panel along the top edge, drawn with the same kit.
//! The clock is an async task view (tokio) that messages the view tree once a second.

use std::time::Duration;

use kit_spike::host::driver::{AgentIdExt, XilemApp};
use kit_spike::host::{self, HostConfig, SurfaceSpec};
use masonry::layout::AsUnit;
use masonry::peniko::Color;
use smithay_client_toolkit::shell::wlr_layer::Anchor;
use xilem_core::fork;
use xilem_masonry::WidgetView;
use xilem_masonry::style::Style as _;
use xilem_masonry::view::{CrossAxisAlignment, FlexSpacer, MainAxisAlignment, flex_row, label, task, text_button};

struct Panel {
    now: String,
    launcher_open: bool,
}

fn clock_text() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (h, m, s) = ((secs / 3600) % 24, (secs / 60) % 60, secs % 60);
    format!("{h:02}:{m:02}:{s:02} UTC")
}

fn panel(state: &mut Panel) -> impl WidgetView<Panel> + use<> {
    let bar = flex_row((
        text_button(if state.launcher_open { "Close" } else { "Apps" }, |s: &mut Panel| {
            s.launcher_open = !s.launcher_open
        })
        .agent_id("apps-button"),
        label(if state.launcher_open { "Launcher open" } else { "Workspace 1" }).agent_id("workspace-label"),
        FlexSpacer::Flex(1.0),
        label(state.now.clone()).agent_id("clock"),
        FlexSpacer::Flex(1.0),
        label("Agents: 2 running").agent_id("agents-label"),
    ))
    .main_axis_alignment(MainAxisAlignment::Start)
    .cross_axis_alignment(CrossAxisAlignment::Center)
    .padding(6.px());
    fork(
        bar,
        task(
            |proxy, _: &mut Panel| async move {
                let mut tick = tokio::time::interval(Duration::from_secs(1));
                loop {
                    tick.tick().await;
                    if proxy.message(()).is_err() {
                        break;
                    }
                }
            },
            |s: &mut Panel, ()| s.now = clock_text(),
        ),
    )
}

fn main() {
    let app = XilemApp::new(Panel { now: clock_text(), launcher_open: false }, panel, |_| false);
    let config = HostConfig {
        surface: SurfaceSpec::Panel { namespace: "kit-panel".into(), edge: Anchor::TOP, thickness: 44 },
        base_color: Color::from_rgba8(0x0f, 0x17, 0x2a, 0xd0),
        agent_name: "panel".into(),
    };
    if let Err(e) = host::run(config, Box::new(app)) {
        eprintln!("kit-panel: {e}");
        std::process::exit(1);
    }
}
